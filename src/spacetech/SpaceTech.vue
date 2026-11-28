<script setup>
// SPACE TECH (Knowledge as Currency, Stage 5's scene, on a sample sky until the Portfolio's universe
// door exists), by his rules of Nov 28: the universe of country galaxies; a galaxy's rulers as suns
// paced by a year of commits; a ruler's GROUPS (as their own Castle arranges them) around their sun;
// a group's ROOMS as planets, each with its moons (themes, worlds, skills, big workflows) and its
// asteroids (small workflows). Books are not in the sky. Drawn by scene.js on Deep Space (recipe by
// Ashran Helmi).
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue'
import sampleSky from './sample-universe.json'
import { GROUPS_SHOWN, QUALITIES, ROOMS_SHOWN, circling, qualityFor, readUniverse, roomsOf, searchUniverse, shownAndMore } from './universe.js'
import { createSky } from './scene.js'
import GlassSelect from '../components/GlassSelect.vue'
import { galaxyLevel } from './galaxyLevel.js'
import { starLevel } from './starLevel.js'
import { groupLevel } from './groupLevel.js'

const props = defineProps({
  active: { type: Boolean, default: true }, // false while the Library is covered: the GPU rests
  query: { type: String, default: '' }, // the Library's search box: light what holds it
})

const QUALITY_KEY = 'castle.spacetech.quality'
const QUALITY_OPTIONS = [
  { value: 'still', label: 'Still' },
  { value: 'low', label: 'Low' },
  { value: 'medium', label: 'Medium' },
  { value: 'high', label: 'High' },
]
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
  // a room clicked in its group: fly to it and spread what circles it
  if (p?.kind === 'room' && here.value.level === 'group' && !p.room.private && here.value.room !== p.id) {
    const at = trail.value.findLastIndex((s) => s.level === 'group' && !s.room)
    trail.value = [...trail.value.slice(0, at + 1), { level: 'group', label: p.room.label, payload: trail.value[at].payload, room: p.id }]
    sky.value?.current?.chooseRoom(p.id)
  }
}

function visitGroup(ruler, group) {
  if (!sky.value || group.private) return
  const payload = { ruler, group }
  trail.value = [...trail.value.filter((s) => s.level !== 'group'), { level: 'group', label: group.label, payload }]
  picked.value = null
  sky.value.show('group', payload)
}

function visitStar(ruler) {
  if (!sky.value || ruler.state === 'dwarf' || ruler.forming) return
  const payload = { ruler }
  trail.value = [...trail.value.filter((s) => s.level !== 'star' && s.level !== 'group'), { level: 'star', label: ruler.name, payload }]
  picked.value = null
  sky.value.show('star', payload)
}

function chooseItem(room, item, circles) {
  picked.value = { kind: 'item', id: item.id, item, room, circles }
}
const KIND_WORDS = { theme: 'A theme', world: 'A world', skill: 'A skill', workflow: 'A workflow', technology: 'A technology' }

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
  const leavingRoomOnly = here.value.room && trail.value[to].level === 'group' && !trail.value[to].room
  trail.value = trail.value.slice(0, to + 1)
  picked.value = null
  // from a room back to its group: the eye flies out, the group is not built again
  if (leavingRoomOnly) return sky.value?.current?.chooseRoom(null)
  sky.value?.show(here.value.level, here.value.payload)
  if (here.value.room) sky.value?.current?.chooseRoom(here.value.room)
}

const roomCount = (r) => roomsOf(r).length
const itemCount = (r) => roomsOf(r).reduce((n, p) => n + p.items.length, 0)
const leftBehind = (r) => roomsOf(r).flatMap((p) => p.items.map((t) => t.title)).slice(0, 6).join(' · ')
const moreGroups = (r) => shownAndMore(r.groups, GROUPS_SHOWN).more
const moreRooms = (g) => shownAndMore(g.rooms, ROOMS_SHOWN).more

// search: the stars and galaxies that hold the words stay lit, the rest dim; a match opens its technology
const found = computed(() => searchUniverse(universe, props.query))
watch(found, (f) => sky.value?.light(f.lit ? [...f.lit] : null))
function jump(m) {
  picked.value = { kind: 'item', id: m.item.id, item: m.item, room: m.room, circles: m.kind }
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
      levels: { galaxy: galaxyLevel, star: starLevel, group: groupLevel },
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
        <GlassSelect v-model="quality" :options="QUALITY_OPTIONS" aria-label="Sky quality" />
      </label>
    </div>

    <section v-if="query.trim()" class="found" aria-live="polite">
      <p class="found-head">{{ found.total ? `${found.total} found in the sky` : 'Nothing in the sky holds that.' }}</p>
      <button v-for="(m, i) in found.matches" :key="i" @click="jump(m)">
        <span class="found-title">{{ m.item.title }}</span>
        <span class="found-where">{{ m.room.label }} · {{ m.group.label }} · {{ m.ruler.name }} · {{ m.galaxy.label }}</span>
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
          <template v-else>
            <span>{{ picked.ruler.groups.length }} groups · {{ roomCount(picked.ruler) }} rooms · {{ itemCount(picked.ruler) }} made</span>
            <span v-if="moreGroups(picked.ruler).length" class="list">and {{ moreGroups(picked.ruler).length }} more: {{ moreGroups(picked.ruler).map((g) => g.label || 'hidden').join(' · ') }}</span>
          </template>
        </div>
        <button v-if="here.level === 'galaxy' && picked.ruler.state !== 'dwarf' && !picked.ruler.forming" class="st-go" @click="visitStar(picked.ruler)">Visit star</button>
      </template>
      <template v-else-if="picked.kind === 'group'">
        <span class="swatch planet"></span>
        <div class="facts">
          <strong>{{ picked.group.private ? 'A hidden group' : picked.group.label }}</strong>
          <span v-if="picked.group.private">Its ruler keeps it out of the sky.</span>
          <template v-else>
            <span>{{ picked.group.rooms.length }} {{ picked.group.rooms.length === 1 ? 'room' : 'rooms' }}</span>
            <span class="list">{{ picked.group.rooms.map((r) => r.label || 'hidden').slice(0, ROOMS_SHOWN).join(' · ') }}<template v-if="moreRooms(picked.group).length"> and {{ moreRooms(picked.group).length }} more</template></span>
          </template>
        </div>
        <button v-if="here.level === 'star' && !picked.group.private" class="st-go" @click="visitGroup(picked.ruler, picked.group)">Visit group</button>
      </template>
      <template v-else-if="picked.kind === 'room'">
        <span class="swatch planet"></span>
        <div class="facts">
          <strong>{{ picked.room.private ? 'A hidden room' : picked.room.label }}</strong>
          <span v-if="picked.room.private">Its ruler keeps it out of the sky.</span>
          <template v-else>
            <span>{{ circling(picked.room).moons.length }} moons · {{ circling(picked.room).asteroids.length }} small workflows</span>
            <span class="techs">
              <button v-for="t in circling(picked.room).moons.slice(0, 8)" :key="t.id" @click="chooseItem(picked.room, t, 'moon')">{{ t.title }}</button>
              <span v-if="circling(picked.room).moons.length > 8" class="more">and {{ circling(picked.room).moons.length - 8 }} more moons</span>
              <button v-for="t in circling(picked.room).asteroids.slice(0, 6)" :key="t.id" class="small" @click="chooseItem(picked.room, t, 'asteroid')">{{ t.title }} · {{ t.blocks }} blocks</button>
            </span>
          </template>
        </div>
      </template>
      <template v-else-if="picked.kind === 'item'">
        <span class="swatch tech"></span>
        <div class="facts">
          <strong>{{ picked.item.title }}</strong>
          <span>{{ KIND_WORDS[picked.item.kind] ?? 'A technology' }} of {{ picked.room.label }}<template v-if="picked.item.blocks !== null"> · {{ picked.item.blocks }} blocks</template> · {{ picked.circles === 'asteroid' ? 'an asteroid' : 'a moon' }}</span>
          <span class="list">Research arrives with the loader: it comes down into your Castle as a sealed pack.</span>
        </div>
      </template>
    </section>
    <p v-else-if="here.level === 'universe'" class="st-hint">Every galaxy is a country. Click one to see its rulers.</p>
    <p v-else-if="here.level === 'galaxy'" class="st-hint">Every sun is a ruler, their groups circling it. Click a sun.</p>
    <p v-else-if="here.level === 'star'" class="st-hint">These are the ruler's groups, as their Castle arranges them. Click one.</p>
    <p v-else-if="here.level === 'group' && !here.room" class="st-hint">Every planet is a room. Click one to fly to it.</p>
    <p v-else-if="here.room" class="st-hint">Moons are themes, worlds, skills and big workflows; the small rocks are small workflows.</p>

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
.swatch.tech {
  border-radius: 50%;
  background: radial-gradient(circle at 40% 40%, #ffffff 0%, #cfd8ff 40%, #2a3360 100%);
}
.techs {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 2px;
  max-height: 150px;
  overflow: auto;
}
.techs button {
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
.techs button.small {
  color: rgba(220, 230, 255, 0.7);
  font-size: 11px;
}
.techs button:hover {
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
