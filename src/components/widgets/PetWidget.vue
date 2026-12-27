<script setup>
// HOME's PET card: a small animal that follows the pointer, naps when nothing happens and is glad when the companion answers.
// pet.js says what it does and draws it. Nothing is drawn while it is settled asleep, while HOME is not the room in view,
// or beyond one still picture when the member's system asks for less motion.
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, shallowRef, watch } from 'vue'
import { petRead, petSave } from '../../api/castle.js'
import { allPets, draw, drawYarn, newPet, PATTERNS, petFrom, rollYarn, settled, SHAPES, step, WORDS } from './pet.js'
import HelpTip from '../HelpTip.vue'

const props = defineProps({
  // HOME is the room in view
  visible: { type: Boolean, default: true },
  // the answers that came in HOME's Chat: the pet is glad of each new one
  replies: { type: Number, default: 0 },
})
defineOptions({ inheritAttrs: false })

const OUT = 200 // the walking pet's canvas, px
const OWN_MAX = 12 // pet.rs OWN_MAX
const START = { name: '', shape: 'cat', pattern: 'plain', tails: 1, coat: '#8f7ad6', pale: '#ffffff', marks: '#5b3fa8', eye: '#ffc44d', glow: false }

const saved = shallowRef({ kind: 'black', own: [] })
const readFailed = ref(false)
const note = ref('')
const saving = ref(false)
const gearOpen = ref(false)
const sure = ref(false)
const panelAt = ref({ top: 0, left: 0 })
const maker = reactive({ ...START })
const out = ref(false)
const playing = ref(false)
const state = ref('sit')

const card = ref(null)
const gear = ref(null)
const kinds = ref(null)
const room = ref(null)
const cardCanvas = ref(null)
const outCanvas = ref(null)
const ballCanvas = ref(null)
const preview = ref(null)

const pets = computed(() => allPets(saved.value.own))
const chosen = computed(() => pets.value.find((p) => p.id === saved.value.kind) ?? pets.value[0])
const query = window.matchMedia?.('(prefers-reduced-motion: reduce)')
const calm = ref(query?.matches ?? false)
const words = computed(() => (calm.value ? '' : playing.value && state.value === 'happy' ? 'What a game' : WORDS[state.value]))

// ---------- the pet moving ----------
let W = 0
let H = 0
const pet = newPet(0, 0)
let yarn = null
let mouse = { x: -9999, y: -9999, moved: 0, seen: false }
let clicked = false
let glad = false
let last = 0
let raf = 0
const pictures = new Map()

const scale = () => Math.min(1.25, (H / 170) * 1.25, W / 210)
const floor = () => H - 14
const many = () => (chosen.value.look.tails ?? 1) > 1
// a fan of tails needs more room than one
const edge = () => Math.min(W / 2, (many() ? 84 : 40) * scale())
const between = (v, a, b) => Math.max(a, Math.min(b, v))

function look() {
  const { id, look: l } = chosen.value
  if (!l.picture) return l
  let img = pictures.get(id)
  if (!img) {
    img = new Image()
    img.onload = () => paint()
    img.src = l.picture
    pictures.set(id, img)
  }
  return { ...l, picture: img }
}

// The pointer in the card's own px (a theme may bend or shrink the card), and whether it is near.
function inCard() {
  const r = room.value?.getBoundingClientRect()
  if (!r?.width) return { x: pet.x, y: 0, near: false }
  return {
    x: ((mouse.x - r.left) * W) / r.width,
    y: ((mouse.y - r.top) * H) / r.height,
    near: mouse.x > r.left - 80 && mouse.x < r.right + 80 && mouse.y > r.top - 80 && mouse.y < r.bottom + 80,
  }
}

function frame(now) {
  raf = 0
  const dt = between((now - last) / 1000 || 0.016, 0, 0.05)
  last = now
  let still = (now - mouse.moved) / 1000
  const at = inCard()
  let target
  if (yarn) {
    const [a, b, force] = out.value ? [20, window.innerWidth - 20, 420] : [16, W - 16, 210]
    const did = rollYarn(yarn, pet, dt, a, b, force)
    clicked = did === 'hit'
    target = { x: yarn.x - Math.sign(yarn.vx || pet.dir) * 14, y: yarn.y }
    still = 0
    if (did === 'done') {
      yarn = null
      glad = true
    }
  } else if (out.value) {
    target = { x: mouse.x + (mouse.x < pet.x ? 26 : -26), y: Math.min(window.innerHeight - 6, mouse.y + 34) }
  } else {
    target = { x: at.near ? between(at.x, edge(), W - edge()) : pet.x, y: floor() }
  }
  step(pet, dt, { target, still, click: clicked, reply: glad })
  clicked = glad = false
  if (playing.value && !yarn && pet.state !== 'happy') playing.value = false
  if (!out.value && !yarn) pet.look = at.near ? [between(((at.x - pet.x) * pet.dir) / 60, -2.6, 2.6), between((at.y - H / 2) / 80, -2, 2)] : [0, 0]
  state.value = pet.state
  paint()
  if (!settled(pet)) wake()
}

function wake() {
  if (raf || !props.visible || !W) return
  if (calm.value) return paint()
  if (settled(pet) || performance.now() - last > 200) last = performance.now()
  raf = requestAnimationFrame(frame)
}

function sized(canvas, w, h) {
  const dpr = Math.min(2, window.devicePixelRatio || 1)
  if (canvas.width !== Math.round(w * dpr)) canvas.width = Math.round(w * dpr)
  if (canvas.height !== Math.round(h * dpr)) canvas.height = Math.round(h * dpr)
  const c = canvas.getContext('2d')
  c.setTransform(dpr, 0, 0, dpr, 0, 0)
  c.clearRect(0, 0, w, h)
  return c
}

function paint() {
  if (!cardCanvas.value || !W) return
  const c = sized(cardCanvas.value, W, H)
  c.fillStyle = 'rgba(140, 175, 225, 0.14)'
  c.beginPath()
  c.ellipse(W / 2, floor() + 2, W * 0.45, 9, 0, 0, 7)
  c.fill()
  const place = (ctx, x, y, work) => {
    ctx.save()
    ctx.translate(x, y)
    work()
    ctx.restore()
  }
  if (!out.value) {
    if (yarn) place(c, yarn.x, yarn.y - 11, () => drawYarn(c, 11, yarn.turn))
    place(c, pet.x, pet.y, () => draw(c, pet, look(), scale()))
    return
  }
  if (!outCanvas.value || !ballCanvas.value) return
  const o = sized(outCanvas.value, OUT, OUT)
  place(o, OUT / 2, 150, () => draw(o, pet, look(), 0.85))
  outCanvas.value.style.transform = `translate(${pet.x - OUT / 2}px, ${pet.y - 150}px)`
  const b = sized(ballCanvas.value, 40, 40)
  if (!yarn) return
  place(b, 20, 20, () => drawYarn(b, 11, yarn.turn))
  ballCanvas.value.style.transform = `translate(${yarn.x - 20}px, ${yarn.y - 31}px)`
}

function resize() {
  W = room.value?.clientWidth ?? 0
  H = room.value?.clientHeight ?? 0
  if (!W || !H) return
  if (!out.value) {
    pet.x = pet.x ? between(pet.x, edge(), W - edge()) : W / 2
    pet.y = floor()
    if (yarn) yarn.y = floor()
  }
  paint()
  wake()
}

function goOut() {
  const r = room.value.getBoundingClientRect()
  yarn = null
  playing.value = false
  out.value = !out.value
  if (out.value) {
    pet.x += r.left
    pet.y += r.top
    // no pointer yet (a keyboard press): it waits beside its card
    if (!mouse.seen) Object.assign(mouse, { x: pet.x, y: pet.y - 34 })
  } else {
    pet.x = W / 2
    pet.y = floor()
  }
  mouse.moved = performance.now()
  // the walking canvas is there after the next draw of the page
  requestAnimationFrame(paint)
  wake()
}

// A smaller window never leaves the walking pet outside it.
function onWindow() {
  if (!out.value) return
  pet.x = between(pet.x, 30, window.innerWidth - 30)
  pet.y = between(pet.y, 60, window.innerHeight - 6)
  mouse.x = between(mouse.x, 0, window.innerWidth)
  mouse.y = between(mouse.y, 0, window.innerHeight)
  if (yarn) yarn.y = pet.y
  paint()
  wake()
}

function throwYarn() {
  yarn = out.value
    ? { x: between(pet.x + 120, 60, window.innerWidth - 60), y: pet.y, vx: 0, turn: 0, hits: 0 }
    : { x: pet.x > W / 2 ? W * 0.2 : W * 0.8, y: floor(), vx: 0, turn: 0, hits: 0 }
  playing.value = true
  wake()
}

function onMove(event) {
  if (!props.visible) return
  mouse.seen = true
  mouse.x = event.clientX
  mouse.y = event.clientY
  if (!out.value && !inCard().near) return
  mouse.moved = performance.now()
  wake()
}
function onDown(event) {
  if (gearOpen.value && !event.target.closest?.('.pet-panel') && !event.target.closest?.('.pet .gear')) closeGear()
  if (!props.visible || event.target.closest?.('button, input, select, textarea, a, .pet-panel') || (!out.value && !inCard().near)) return
  clicked = true
  wake()
}
function onKey(event) {
  if (event.key !== 'Escape' || !gearOpen.value) return
  closeGear()
  gear.value?.focus()
}
function onCalm() {
  calm.value = query.matches
  if (calm.value) keepStill()
  else wake()
}
function keepStill() {
  cancelAnimationFrame(raf)
  raf = 0
  yarn = null
  playing.value = false
  out.value = false
  Object.assign(pet, newPet(W / 2, floor()))
  state.value = 'sit'
  paint()
}

watch(() => props.replies, () => {
  if (calm.value) return
  glad = true
  wake()
})
watch(() => props.visible, (now) => {
  if (now) return wake()
  cancelAnimationFrame(raf)
  raf = 0
  closeGear()
})
watch(chosen, () => {
  if (!out.value && W) pet.x = between(pet.x, edge(), W - edge())
  paint()
  wake()
})

// ---------- the gear: which pet, and the member's own ----------
function toggleGear() {
  if (gearOpen.value) return closeGear()
  note.value = ''
  const box = card.value.getBoundingClientRect()
  const below = box.bottom + 6
  panelAt.value = { left: between(box.left, 8, Math.max(8, window.innerWidth - 348)), top: below + 470 > window.innerHeight ? Math.max(8, box.top - 476) : below }
  gearOpen.value = true
  focusChosen()
}
async function focusChosen() {
  await nextTick()
  kinds.value?.querySelector('.on')?.focus({ preventScroll: true })
}
function closeGear() {
  gearOpen.value = false
  sure.value = false
}

// `change` makes the new pets from the ones kept, so nothing is saved before those were read.
async function save(change) {
  if (saving.value) return false
  saving.value = true
  note.value = ''
  await reading
  if (readFailed.value) {
    note.value = 'Your pets could not be read, so nothing is changed. Restart Castle and try again.'
    saving.value = false
    return false
  }
  try {
    saved.value = await petSave(change(saved.value))
    return true
  } catch (reason) {
    note.value = String(reason)
    return false
  } finally {
    saving.value = false
    sure.value = false
  }
}
const pick = (id) => save((kept) => ({ ...kept, kind: id }))
async function add(own) {
  const id = `own-${Date.now()}`
  if (await save((kept) => ({ kind: id, own: [...kept.own, { ...own, id }] }))) Object.assign(maker, START)
}
async function remove() {
  if (!sure.value) return (sure.value = true)
  const id = chosen.value.id
  pictures.delete(id)
  if (await save((kept) => ({ kind: 'black', own: kept.own.filter((o) => o.id !== id) }))) focusChosen()
}

// A picture of the member's is made small (256 px) before it is kept; an animated one keeps its first picture.
async function takePicture(event) {
  const file = event.target.files[0]
  event.target.value = ''
  if (!file) return
  try {
    const img = await createImageBitmap(file)
    const k = Math.min(1, 256 / Math.max(img.width, img.height))
    const canvas = document.createElement('canvas')
    canvas.width = Math.max(1, Math.round(img.width * k))
    canvas.height = Math.max(1, Math.round(img.height * k))
    canvas.getContext('2d').drawImage(img, 0, 0, canvas.width, canvas.height)
    img.close()
    await add({ name: maker.name.trim() || file.name.replace(/\.[^.]+$/, ''), picture: canvas.toDataURL('image/webp', 0.9) })
  } catch {
    note.value = 'That file could not be read as a picture.'
  }
}

watch([maker, preview], () => {
  if (!preview.value) return
  const c = sized(preview.value, 130, 104)
  c.translate(82, 92)
  draw(c, newPet(0, 0), petFrom(maker), 0.86)
}, { flush: 'post' })

async function readPets() {
  try {
    saved.value = await petRead()
  } catch {
    readFailed.value = true
  }
}
const reading = readPets()

let sizes
onMounted(() => {
  sizes = new ResizeObserver(resize)
  sizes.observe(room.value)
  window.addEventListener('pointermove', onMove, { passive: true })
  window.addEventListener('pointerdown', onDown, true)
  window.addEventListener('keydown', onKey)
  query?.addEventListener?.('change', onCalm)
  window.addEventListener('resize', onWindow)
  mouse.moved = performance.now()
})
onBeforeUnmount(() => {
  cancelAnimationFrame(raf)
  raf = 0
  sizes?.disconnect()
  window.removeEventListener('pointermove', onMove)
  window.removeEventListener('pointerdown', onDown, true)
  window.removeEventListener('keydown', onKey)
  window.removeEventListener('resize', onWindow)
  query?.removeEventListener?.('change', onCalm)
})
</script>

<template>
  <div ref="card" class="widget pet">
    <div class="top">
      <span class="head">PET</span>
      <span class="does">{{ out ? 'Out for a walk' : words }}</span>
    </div>
    <div ref="room" class="room">
      <canvas ref="cardCanvas" role="img" :aria-label="chosen.look.label"></canvas>
    </div>
    <div v-if="!calm" class="acts">
      <button type="button" @click="goOut">{{ out ? 'Call it home' : 'Let it out' }}</button>
      <button type="button" :disabled="playing" @click="throwYarn">Throw the yarn</button>
    </div>
    <button ref="gear" class="gear" type="button" :class="{ on: gearOpen }" aria-label="Pet settings" title="Choose your pet, or make one" :aria-expanded="gearOpen" @click="toggleGear">
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h9M19 7h1M4 17h1M11 17h9" /><circle cx="16" cy="7" r="2.5" /><circle cx="8" cy="17" r="2.5" /></svg>
    </button>

    <Teleport to="body">
      <div v-if="out" v-show="visible" class="pet-out" aria-hidden="true">
        <canvas v-show="playing" ref="ballCanvas" class="pet-ball"></canvas>
        <canvas ref="outCanvas" class="pet-walks"></canvas>
      </div>
      <div v-if="gearOpen" class="pet-panel" role="dialog" aria-label="Pet settings" :style="{ top: `${panelAt.top}px`, left: `${panelAt.left}px` }">
        <span class="panel-head">YOUR PET</span>
        <div ref="kinds" class="kinds" role="group" aria-label="Your pet">
          <button v-for="p in pets" :key="p.id" type="button" :class="{ on: p.id === chosen.id }" :aria-pressed="p.id === chosen.id" @click="pick(p.id)">{{ p.look.label }}</button>
        </div>
        <button v-if="chosen.own" type="button" class="wide" @click="remove">{{ sure ? `Sure? Press again to remove ${chosen.look.label}` : `Remove ${chosen.look.label}` }}</button>

        <span class="panel-head">MAKE YOUR OWN<HelpTip block text="Up to twelve, kept on this computer. A picture of your own hops and tilts but cannot move its legs; one with a clear background looks best, and an animated one keeps its first picture." /></span>
        <div class="made">
          <canvas ref="preview" aria-hidden="true"></canvas>
          <div class="fields">
            <label>Name<input v-model="maker.name" type="text" maxlength="24" placeholder="My pet" /></label>
            <label>Tails: {{ maker.tails }}<input v-model.number="maker.tails" type="range" min="1" max="9" /></label>
          </div>
        </div>
        <div class="pairs" role="group" aria-label="Shape">
          <button v-for="s in SHAPES" :key="s" type="button" :class="{ on: maker.shape === s }" :aria-pressed="maker.shape === s" @click="maker.shape = s">{{ s }}</button>
        </div>
        <div class="pairs" role="group" aria-label="Markings">
          <button v-for="s in PATTERNS" :key="s" type="button" :class="{ on: maker.pattern === s }" :aria-pressed="maker.pattern === s" @click="maker.pattern = s">{{ s }}</button>
        </div>
        <div class="colours">
          <label>Fur<input v-model="maker.coat" type="color" /></label>
          <label>Second<input v-model="maker.pale" type="color" /></label>
          <label>Marks<input v-model="maker.marks" type="color" /></label>
          <label>Eyes<input v-model="maker.eye" type="color" /></label>
          <label>Glow<input v-model="maker.glow" type="checkbox" /></label>
        </div>
        <div class="pairs">
          <button type="button" :disabled="saving || saved.own.length >= OWN_MAX" @click="add({ ...maker })">Keep this pet</button>
          <label class="file" :class="{ off: saving || saved.own.length >= OWN_MAX }">Use my picture<input type="file" accept="image/png,image/webp,image/gif,image/jpeg" :disabled="saving || saved.own.length >= OWN_MAX" @change="takePicture" /></label>
        </div>
        <p v-if="note" class="hint bad" role="alert">{{ note }}</p>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.pet {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 230px;
  min-height: 210px;
  padding: 14px 16px 12px;
  overflow: hidden;
}

.top {
  display: flex;
  gap: 10px;
  align-items: baseline;
  padding-right: 48px;
}

.head {
  font-size: 11px;
  letter-spacing: 0.16em;
  color: var(--text-dim);
}

.does {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-size: 11px;
  color: var(--text-dim);
}

/* the canvas never gives the room its size, so measuring the room cannot feed back */
.room {
  position: relative;
  flex: 1 1 auto;
  min-height: 90px;
}

.room canvas {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
}

.acts {
  display: flex;
  flex: none;
  gap: 6px;
}

.acts button {
  flex: 1;
  padding: 4px 8px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--accent) 12%, transparent);
  color: var(--text);
  font: inherit;
  font-size: 12px;
  white-space: nowrap;
  cursor: pointer;
}

.acts button:hover:not(:disabled) {
  background: color-mix(in srgb, var(--accent) 28%, transparent);
}

.acts button:disabled {
  opacity: 0.55;
  cursor: default;
}

.gear {
  position: absolute;
  top: 8px;
  right: 34px; /* beside the close button in the widget corner (App.vue) */
  display: grid;
  place-items: center;
  width: 24px;
  height: 24px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--text-dim);
  cursor: pointer;
  opacity: 0;
  transition: opacity 0.15s ease;
}

.pet:hover .gear,
.pet:focus-within .gear,
.gear.on {
  opacity: 1;
}

.gear:hover,
.gear.on {
  color: var(--text);
  background: color-mix(in srgb, var(--accent) 18%, transparent);
}

.gear svg {
  width: 15px;
  height: 15px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
}
</style>

<!-- the panel and the walking pet are teleported to the page, so they are styled outside this card's scope -->
<style>
/* over HOME's cards, under every panel; it never takes a click */
.pet-out {
  position: fixed;
  inset: 0;
  z-index: 45;
  overflow: hidden;
  pointer-events: none;
}

.pet-out canvas {
  position: absolute;
  top: 0;
  left: 0;
}

.pet-walks {
  width: 200px;
  height: 200px;
}

.pet-ball {
  width: 40px;
  height: 40px;
}

.pet-panel {
  position: fixed;
  z-index: 60;
  display: flex;
  flex-direction: column;
  gap: 8px;
  box-sizing: border-box; /* toggleGear places it by this width */
  width: 340px;
  max-height: min(470px, calc(100vh - 16px));
  overflow: auto;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: var(--background, #0c1424);
  color: var(--text);
  box-shadow: 0 12px 36px rgba(0, 0, 0, 0.45);
  font-size: 12px;
  scrollbar-width: var(--scrollbar-width);
  scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);
}

/* a head with its (?): the bubble spans the panel's width under the head */
.pet-panel .panel-head {
  position: relative;
  display: flex;
  align-items: center;
  font-size: 10px;
  letter-spacing: 0.16em;
  color: var(--text-dim);
}

.pet-panel .kinds,
.pet-panel .pairs {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.pet-panel .pairs > * {
  flex: 1 0 auto;
}

.pet-panel .kinds button,
.pet-panel .pairs button,
.pet-panel .wide,
.pet-panel .file {
  max-width: 100%;
  overflow: hidden;
  padding: 6px 9px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--accent) 10%, transparent);
  color: var(--text);
  font: inherit;
  text-align: center;
  text-overflow: ellipsis;
  white-space: nowrap;
  cursor: pointer;
}

.pet-panel .pairs[aria-label] button::first-letter {
  text-transform: uppercase;
}

.pet-panel .kinds button:hover:not(:disabled),
.pet-panel .pairs button:hover:not(:disabled),
.pet-panel .wide:hover:not(:disabled),
.pet-panel .file:hover:not(.off),
.pet-panel .file:focus-within {
  background: color-mix(in srgb, var(--accent) 26%, transparent);
}

.pet-panel button.on {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 34%, transparent) !important;
}

.pet-panel button:disabled,
.pet-panel .file.off {
  opacity: 0.55;
  cursor: default;
}

.pet-panel .file input {
  position: absolute;
  width: 1px;
  height: 1px;
  opacity: 0;
}

.pet-panel .made {
  display: flex;
  gap: 10px;
  align-items: center;
}

.pet-panel .made canvas {
  flex: none;
  width: 130px;
  height: 104px;
}

.pet-panel .fields {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
}

.pet-panel label {
  color: var(--text-dim);
}

.pet-panel .file {
  color: var(--text);
}

.pet-panel .fields input {
  display: block;
  box-sizing: border-box;
  width: 100%;
  margin: 3px 0 0;
}

.pet-panel .fields input[type='text'] {
  padding: 6px 8px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--text) 6%, transparent);
  color: var(--text);
  font: inherit;
}

.pet-panel input[type='range'],
.pet-panel input[type='checkbox'] {
  accent-color: var(--accent);
}

.pet-panel .colours {
  display: flex;
  gap: 6px;
}

.pet-panel .colours label {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 3px;
  align-items: center;
}

.pet-panel .colours input {
  box-sizing: border-box;
  height: 26px;
  margin: 0;
  cursor: pointer;
}

.pet-panel .colours input[type='color'] {
  width: 100%;
  padding: 2px;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: transparent;
}

.pet-panel .hint {
  margin: 0;
  font-size: 11px;
  line-height: 1.45;
}

.pet-panel .hint.bad {
  color: var(--warn, #ffb37a);
}
</style>
