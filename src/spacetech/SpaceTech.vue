<script setup>
// SPACE TECH (Knowledge as Currency, Stage 5's scene, on a sample sky until the Portfolio's universe
// door exists): the universe of country galaxies, then a galaxy's rulers as stars, then a star's
// planets with their asteroid belts of books and their moons of technologies; a book opens the
// TECH TREE on its chip. The sky is drawn by scene.js on Deep Space (recipe by Ashran Helmi).
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue'
import sampleSky from './sample-universe.json'
import { QUALITIES, qualityFor, readUniverse, searchUniverse } from './universe.js'
import { createSky } from './scene.js'
import { galaxyLevel } from './galaxyLevel.js'
import { starLevel } from './starLevel.js'

const props = defineProps({
  active: { type: Boolean, default: true }, // false while the Library is covered: the GPU rests
  query: { type: String, default: '' }, // the Library's search box: light what holds it
})
const emit = defineEmits(['open-book'])

const QUALITY_KEY = 'castle.spacetech.quality'
const universe = readUniverse(sampleSky)
const canvas = ref(null)
const sky = shallowRef(null)
const labels = ref([])
const picked = ref(null) // { kind, id, ... } what the panel shows
const trail = ref([{ level: 'universe', label: 'Universe' }]) // where the view is: universe > galaxy > star
const problem = ref('')
const quality = ref(rememberedQuality())

function rememberedQuality() {
  try {
    const q = localStorage.getItem(QUALITY_KEY)
    if (q && QUALITIES[q]) return q
  } catch {
    // first run below
  }
  return ''
}

function firstQuality() {
  let gpu = ''
  try {
    // a throwaway context, only to read the GPU's name
    const probe = document.createElement('canvas')
    const gl = probe.getContext('webgl2') || probe.getContext('webgl')
    const info = gl.getExtension('WEBGL_debug_renderer_info')
    gpu = info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER)
  } catch {
    // an unknown GPU is judged by the processor count
  }
  return qualityFor({
    cores: navigator.hardwareConcurrency || 4,
    memory: navigator.deviceMemory,
    gpu,
    reducedMotion: window.matchMedia?.('(prefers-reduced-motion: reduce)')?.matches ?? false,
  })
}

watch(quality, (q, before) => {
  try {
    localStorage.setItem(QUALITY_KEY, q)
  } catch {
    // the choice holds until Castle closes
  }
  if (!before) return // the first-run pick, made before the sky was built
  sky.value?.setQuality(q)
  // the swirls are counted when a level is built: build the current one again
  const here = trail.value[trail.value.length - 1]
  sky.value?.show(here.level, here.payload)
})

const here = computed(() => trail.value[trail.value.length - 1])

function onPick(p) {
  picked.value = p
  // a planet clicked at the star: fly to it and spread its belt
  if (p?.kind === 'planet' && here.value.level === 'star' && !p.planet.private && here.value.planet !== p.id) {
    const star = trail.value.findLastIndex((s) => s.level === 'star' && !s.planet)
    trail.value = [...trail.value.slice(0, star + 1), { level: 'star', label: p.planet.label, payload: trail.value[star].payload, planet: p.id }]
    sky.value?.current?.choosePlanet(p.id)
  }
}

function visitStar(ruler) {
  if (!sky.value || ruler.state === 'dwarf' || ruler.forming) return
  const payload = { ruler }
  trail.value = [...trail.value.filter((s) => s.level !== 'star'), { level: 'star', label: ruler.name, payload }]
  picked.value = null
  sky.value.show('star', payload)
}

function chooseBook(planet, book) {
  picked.value = { kind: 'book', id: book.ref, book, planet }
}

const isSample = (ref) => String(ref).startsWith('sample/')

function openBook(p) {
  if (isSample(p.book.ref)) return
  emit('open-book', { ref: p.book.ref, shelf: p.planet.key })
}

function enterGalaxy(key) {
  const g = universe.galaxies.find((x) => x.key === key)
  if (!g || !sky.value) return
  const payload = { galaxy: g, index: universe.galaxies.indexOf(g) }
  trail.value = [trail.value[0], { level: 'galaxy', label: g.label, payload }]
  picked.value = null
  sky.value.show('galaxy', payload)
}

function back(to = trail.value.length - 2) {
  if (to < 0) return
  const leavingPlanetOnly = here.value.planet && trail.value[to].level === 'star' && !trail.value[to].planet
  trail.value = trail.value.slice(0, to + 1)
  picked.value = null
  // from a planet back to its star: the eye flies out, the star is not built again
  if (leavingPlanetOnly) return sky.value?.current?.choosePlanet(null)
  sky.value?.show(here.value.level, here.value.payload)
  if (here.value.planet) sky.value?.current?.choosePlanet(here.value.planet)
}

const planetCount = (r) => r.planets.length
const bookCount = (r) => r.planets.reduce((n, p) => n + p.books.length, 0)
const leftBehind = (r) => r.planets.flatMap((p) => [...p.technologies.map((t) => t.title), ...p.books.map((b) => b.title)]).slice(0, 6).join(' · ')

// search: the stars and galaxies that hold the words stay lit, the rest dim; a match jumps to its book
const found = computed(() => searchUniverse(universe, props.query))
watch(found, (f) => sky.value?.light(f.lit ? [...f.lit] : null))
function jump(m) {
  if (m.kind === 'book' && !isSample(m.item.ref)) emit('open-book', { ref: m.item.ref, shelf: m.planet.key })
  else picked.value = m.kind === 'book' ? { kind: 'book', id: m.item.ref, book: m.item, planet: m.planet } : { kind: 'tech', id: m.item.id, tech: m.item, planet: m.planet }
}

function syncActive() {
  sky.value?.setActive(props.active && document.visibilityState !== 'hidden')
}

onMounted(() => {
  if (!quality.value) quality.value = firstQuality()
  try {
    const s = createSky(canvas.value, {
      universe,
      quality: quality.value,
      onPick,
      onLabels: (list) => (labels.value = list),
      levels: { galaxy: galaxyLevel, star: starLevel },
    })
    sky.value = s
    s.show('universe')
    if (found.value.lit) s.light([...found.value.lit])
  } catch (reason) {
    problem.value = 'This computer could not start the 3D sky.'
    console.warn('[Castle] space tech', reason)
    return
  }
  document.addEventListener('visibilitychange', syncActive)
  syncActive()
})

watch(() => props.active, syncActive)

onBeforeUnmount(() => {
  document.removeEventListener('visibilitychange', syncActive)
  sky.value?.dispose()
  sky.value = null
})

defineExpose({ enterGalaxy })
</script>

<template>
  <div class="spacetech">
    <canvas ref="canvas" />
    <div class="labels" aria-hidden="true">
      <span v-for="l in labels" :key="`${l.kind}:${l.id}`" class="st-label" :class="[l.kind, { selected: l.selected, dim: l.dim }]" :style="{ transform: `translate(${l.x}px, ${l.y}px)` }">
        <span class="tick"></span>
        <span class="st-text">{{ l.text }}</span>
      </span>
    </div>

    <nav class="trail" aria-label="Where you are">
      <template v-for="(step, i) in trail" :key="i">
        <button v-if="i < trail.length - 1" @click="back(i)">{{ step.label }}</button>
        <span v-else class="st-here">{{ step.label }}</span>
        <span v-if="i < trail.length - 1" class="sep">›</span>
      </template>
    </nav>

    <div class="corner">
      <span v-if="universe.sample" class="sample" title="The real universe arrives from the Portfolio in a later stage">Sample sky</span>
      <label class="quality">
        Quality
        <select v-model="quality" aria-label="Sky quality">
          <option value="still">Still</option>
          <option value="low">Low</option>
          <option value="medium">Medium</option>
          <option value="high">High</option>
        </select>
      </label>
    </div>

    <section v-if="query.trim()" class="found" aria-live="polite">
      <p class="found-head">{{ found.total ? `${found.total} found in the sky` : 'Nothing in the sky holds that.' }}</p>
      <button v-for="(m, i) in found.matches" :key="i" @click="jump(m)">
        <span class="found-title">{{ m.item.title }}</span>
        <span class="found-where">{{ m.kind === 'tech' ? 'technology · ' : '' }}{{ m.planet.label }} · {{ m.ruler.name }} · {{ m.galaxy.label }}</span>
      </button>
    </section>

    <section v-if="picked" class="st-card" aria-live="polite">
      <template v-if="picked.kind === 'galaxy'">
        <span class="swatch galaxy"></span>
        <div class="facts">
          <strong>{{ picked.label }}</strong>
          <span>♛ {{ picked.rulers }} {{ picked.rulers === 1 ? 'ruler' : 'rulers' }}</span>
        </div>
        <button class="st-go" @click="enterGalaxy(picked.id)">Enter galaxy</button>
      </template>
      <template v-else-if="picked.kind === 'ruler'">
        <span class="swatch" :class="picked.ruler.state === 'dwarf' ? 'dwarf' : picked.ruler.forming ? 'forming' : 'star'"></span>
        <div class="facts">
          <strong>{{ picked.ruler.forming ? '' : '♛ ' }}{{ picked.ruler.name }}</strong>
          <template v-if="picked.ruler.state === 'dwarf'">
            <span>White dwarf · the technology left</span>
            <span class="list">{{ leftBehind(picked.ruler) || 'No technology' }}</span>
          </template>
          <span v-else-if="picked.ruler.forming">On the way to ruler · {{ picked.ruler.score }} of 100</span>
          <span v-else>{{ planetCount(picked.ruler) }} planets · {{ bookCount(picked.ruler) }} books</span>
        </div>
        <button v-if="here.level === 'galaxy' && picked.ruler.state !== 'dwarf' && !picked.ruler.forming" class="st-go" @click="visitStar(picked.ruler)">Visit star</button>
      </template>
      <template v-else-if="picked.kind === 'planet'">
        <span class="swatch planet"></span>
        <div class="facts">
          <strong>{{ picked.planet.private ? 'A private planet' : picked.planet.label }}</strong>
          <span v-if="picked.planet.private">Its maker keeps it to themselves.</span>
          <template v-else>
            <span>{{ picked.planet.books.length }} books · {{ picked.planet.technologies.length }} moons</span>
            <span class="books">
              <button v-for="b in picked.planet.books.slice(0, 8)" :key="b.ref" @click="chooseBook(picked.planet, b)">{{ b.title }}</button>
              <span v-if="picked.planet.books.length > 8" class="more">and {{ picked.planet.books.length - 8 }} more in the belt</span>
            </span>
          </template>
        </div>
      </template>
      <template v-else-if="picked.kind === 'book'">
        <span class="swatch book"></span>
        <div class="facts">
          <strong class="title">{{ picked.book.title }}</strong>
          <span>A book of {{ picked.planet.label }}</span>
        </div>
        <button class="st-go" :disabled="isSample(picked.book.ref)" :title="isSample(picked.book.ref) ? 'A sample book' : ''" @click="openBook(picked)">Open in Tech tree</button>
      </template>
      <template v-else-if="picked.kind === 'tech'">
        <span class="swatch tech"></span>
        <div class="facts">
          <strong>{{ picked.tech.title }}</strong>
          <span>A technology of {{ picked.planet.label }}</span>
        </div>
      </template>
    </section>
    <p v-else-if="here.level === 'universe'" class="st-hint">Every galaxy is a country. Click one to see its rulers.</p>
    <p v-else-if="here.level === 'galaxy'" class="st-hint">Every star is a ruler, its planets behind it. Click a star.</p>
    <p v-else-if="here.level === 'star' && !here.planet" class="st-hint">Every planet is a category. Click one to fly to it.</p>
    <p v-else-if="here.planet" class="st-hint">Its asteroid belt is its books, its moons are technologies. Click a rock.</p>

    <p class="credit">Deep Space - recipe by Ashran Helmi · ashranhelmi.com</p>
    <p v-if="problem" class="problem">{{ problem }}</p>
  </div>
</template>

<style scoped>
.spacetech {
  position: relative;
  flex: 1;
  min-height: 0;
  overflow: hidden;
  border: 1px solid rgba(96, 160, 255, 0.35);
  border-radius: 14px;
  background: #02030a;
}
canvas {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  display: block;
  touch-action: none;
  cursor: grab;
}
canvas:active {
  cursor: grabbing;
}
.labels {
  position: absolute;
  inset: 0;
  pointer-events: none;
}
.st-label {
  position: absolute;
  left: 0;
  top: 0;
  display: flex;
  align-items: flex-end;
  gap: 0;
  white-space: nowrap;
  transition: opacity 0.2s ease;
}
.st-label .tick {
  width: 34px;
  height: 22px;
  margin-right: 4px;
  border-left: 1px solid rgba(200, 220, 255, 0.7);
  border-top: 1px solid rgba(200, 220, 255, 0.7);
  transform: skewX(-35deg) translate(8px, -18px);
  transform-origin: bottom left;
}
.st-label .st-text {
  transform: translateY(-34px);
  padding-bottom: 3px;
  border-bottom: 1px solid rgba(200, 220, 255, 0.55);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: #e6ecff;
  text-shadow: 0 0 8px rgba(80, 120, 255, 0.8);
}
.st-label.selected .st-text {
  color: #ffd56b;
  font-size: 15px;
  border-color: #ffd56b;
  text-shadow: 0 0 10px rgba(255, 190, 60, 0.8);
}
.st-label.dim {
  opacity: 0.25;
}
.trail {
  position: absolute;
  left: 16px;
  top: 14px;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 14px;
  border: 1px solid rgba(96, 160, 255, 0.45);
  border-radius: 8px;
  background: rgba(3, 8, 24, 0.7);
  font-size: 12px;
  letter-spacing: 0.12em;
  text-transform: uppercase;
}
.trail button {
  border: 0;
  background: none;
  color: #8fb6ff;
  font: inherit;
  letter-spacing: inherit;
  text-transform: inherit;
  cursor: pointer;
}
.trail .st-here {
  color: #ffd56b;
}
.trail .sep {
  color: rgba(200, 220, 255, 0.5);
}
.corner {
  position: absolute;
  right: 16px;
  top: 14px;
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 12px;
}
.sample {
  padding: 4px 10px;
  border: 1px dashed rgba(255, 213, 107, 0.6);
  border-radius: 999px;
  color: #ffd56b;
  letter-spacing: 0.08em;
}
.quality {
  display: flex;
  align-items: center;
  gap: 6px;
  color: rgba(220, 230, 255, 0.8);
}
.quality select {
  padding: 3px 6px;
  border: 1px solid rgba(96, 160, 255, 0.45);
  border-radius: 6px;
  background: rgba(3, 8, 24, 0.85);
  color: #e6ecff;
  font: inherit;
}
.st-card {
  position: absolute;
  right: 16px;
  bottom: 16px;
  display: flex;
  align-items: center;
  gap: 16px;
  min-width: 320px;
  padding: 14px 16px;
  border: 1px solid rgba(96, 200, 255, 0.55);
  border-radius: 12px;
  background: rgba(3, 10, 26, 0.88);
  box-shadow: 0 0 22px rgba(60, 140, 255, 0.25);
}
.swatch {
  flex: none;
  width: 54px;
  height: 54px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.15);
  background: radial-gradient(circle, #ffe9c2 0%, #8a74ff 35%, #1a1650 70%, #050616 100%);
}
.swatch.star {
  background: radial-gradient(circle, #fff6d8 0%, #ffd36b 30%, #a8771f 60%, #120c02 100%);
}
.swatch.dwarf {
  background: radial-gradient(circle, #ffffff 0%, #c9d4ff 22%, #0b0f1e 60%);
}
.swatch.forming {
  background: radial-gradient(circle, #ffffff 0%, #b9a2ff 30%, #2a1f55 65%, #050616 100%);
}
.swatch.planet {
  border-radius: 50%;
  background: radial-gradient(circle at 35% 35%, #9fd0ff 0%, #3c7be0 45%, #0a1a40 100%);
}
.swatch.book {
  border-radius: 40% 55% 45% 60%;
  background: radial-gradient(circle at 40% 40%, #efe2c8 0%, #a8916b 60%, #3a2f22 100%);
}
.swatch.tech {
  border-radius: 50%;
  background: radial-gradient(circle at 40% 40%, #ffffff 0%, #cfd8ff 40%, #2a3360 100%);
}
.books {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 2px;
  max-height: 150px;
  overflow: auto;
}
.books button {
  border: 0;
  padding: 0;
  background: none;
  color: #e6ecff;
  font: inherit;
  font-size: 12px;
  text-transform: none;
  letter-spacing: 0;
  text-align: left;
  cursor: pointer;
}
.books button:hover {
  color: #ffd56b;
}
.more {
  color: rgba(220, 230, 255, 0.6);
  text-transform: none;
  letter-spacing: 0;
  font-size: 11px;
}
.title {
  text-transform: none;
  letter-spacing: 0.02em;
  max-width: 320px;
}
.st-go:disabled {
  filter: grayscale(0.9) brightness(0.6);
  cursor: default;
}
.list {
  color: #e6ecff;
  text-transform: none;
  letter-spacing: 0;
  font-size: 12px;
}
.facts {
  display: flex;
  flex-direction: column;
  gap: 4px;
  flex: 1;
  color: #ffd56b;
  font-size: 13px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}
.facts strong {
  font-size: 16px;
}
.st-go {
  padding: 10px 18px;
  border: 1px solid #ffd56b;
  border-radius: 8px;
  background: linear-gradient(180deg, #e4b04a, #a8771f);
  color: #1d1300;
  font: inherit;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  cursor: pointer;
}
.st-hint {
  position: absolute;
  left: 50%;
  bottom: 18px;
  margin: 0;
  transform: translateX(-50%);
  color: rgba(220, 230, 255, 0.75);
  font-size: 13px;
}
.found {
  position: absolute;
  left: 16px;
  top: 58px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  width: min(380px, 40%);
  max-height: 60%;
  overflow: auto;
  padding: 10px 12px;
  border: 1px solid rgba(255, 213, 107, 0.45);
  border-radius: 10px;
  background: rgba(3, 8, 24, 0.88);
}
.found-head {
  margin: 0 0 6px;
  color: #ffd56b;
  font-size: 12px;
  letter-spacing: 0.08em;
}
.found button {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 1px;
  padding: 5px 6px;
  border: 0;
  border-radius: 6px;
  background: none;
  color: #e6ecff;
  font: inherit;
  text-align: left;
  cursor: pointer;
}
.found button:hover {
  background: rgba(96, 160, 255, 0.15);
}
.found-title {
  font-size: 13px;
}
.found-where {
  color: rgba(200, 215, 255, 0.65);
  font-size: 11px;
}
.credit {
  position: absolute;
  left: 16px;
  bottom: 10px;
  margin: 0;
  color: rgba(220, 230, 255, 0.45);
  font-size: 11px;
}
.problem {
  position: absolute;
  left: 50%;
  top: 50%;
  margin: 0;
  transform: translate(-50%, -50%);
  color: #ffd2a8;
}
</style>
