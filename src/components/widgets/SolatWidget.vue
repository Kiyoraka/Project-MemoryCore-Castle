<script setup>
// HOME's SOLAT card: the prayer times of the JAKIM zone the member chose, the next one and how long until it. The
// times are JAKIM's and are kept on this computer (solat.rs); with none for today the card says so.
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { solatRead, solatSave, solatZones } from '../../api/castle.js'
import { dayInMalaysia, findZones, hijriText, leftWords, newCode, nextPrayer, PRAYERS, REMIND } from './solat.js'
import HelpTip from '../HelpTip.vue'

defineProps({ size: { type: String, default: 'm' } })
// Widgets are handed the whole data bundle; only declared props are used.
defineOptions({ inheritAttrs: false })

const view = ref(null)
const loaded = ref(false)
const problem = ref('')
const now = ref(Date.now())
let timer

// The gear: the zone and the reminder.
const gearOpen = ref(false)
const zones = ref([])
const query = ref('')
const saving = ref('')
const gearNote = ref('')
const card = ref(null)
const input = ref(null)
const panelAt = ref({ top: 0, left: 0 })

// today's times by Malaysia's clock: at midnight the day kept as tomorrow's takes over at once
const day = computed(() => [view.value?.day, view.value?.tomorrow].find((d) => d?.date === dayInMalaysia(now.value)) ?? null)
const next = computed(() => nextPrayer([view.value?.day, view.value?.tomorrow], now.value))
const rows = computed(() => PRAYERS.map(([key, name]) => ({ key, name, time: day.value[key] })))
const where = computed(() => [view.value?.zone, view.value?.places || view.value?.state].filter(Boolean).join(' · '))
const found = computed(() => findZones(zones.value, query.value))
const extra = computed(() => newCode(zones.value, query.value))

async function read(force = false) {
  try {
    view.value = await solatRead(force)
    problem.value = ''
  } catch (reason) {
    problem.value = String(reason)
  }
  loaded.value = true
}

// Every ten seconds the count moves on; a new day in Malaysia, or a day still without times, is read again.
let readAt = 0
function tick() {
  if (document.visibilityState !== 'visible') return
  now.value = Date.now()
  const stale = view.value && (view.value.today !== dayInMalaysia(now.value) || !view.value.day)
  if (now.value - readAt > (stale ? 60e3 : 3600e3)) {
    readAt = now.value
    read()
  }
}

async function toggleGear() {
  gearOpen.value = !gearOpen.value
  if (!gearOpen.value) return
  gearNote.value = ''
  query.value = ''
  const box = card.value?.getBoundingClientRect()
  if (box) {
    const below = box.bottom + 6
    panelAt.value = { left: Math.min(Math.max(8, box.left), window.innerWidth - 328), top: below + 430 > window.innerHeight ? Math.max(8, box.top - 436) : below }
  }
  await nextTick()
  input.value?.focus()
  try {
    zones.value = await solatZones()
  } catch (reason) {
    gearNote.value = String(reason)
  }
}

async function save(zone, minutes) {
  if (saving.value) return
  saving.value = zone
  gearNote.value = ''
  try {
    view.value = await solatSave(zone, minutes)
    query.value = ''
  } catch (reason) {
    gearNote.value = String(reason)
  } finally {
    saving.value = ''
  }
}

const choose = (zone) => save(zone, view.value?.remindMinutes ?? 0)

function onKey(event) {
  if (event.key === 'Escape') gearOpen.value = false
}

function onPointer(event) {
  if (event.target.closest?.('.solat-panel') || event.target.closest?.('.solat .opens')) return
  gearOpen.value = false
}

onMounted(() => {
  tick()
  timer = setInterval(tick, 10e3)
  document.addEventListener('visibilitychange', tick)
  window.addEventListener('keydown', onKey)
  window.addEventListener('pointerdown', onPointer, true)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  document.removeEventListener('visibilitychange', tick)
  window.removeEventListener('keydown', onKey)
  window.removeEventListener('pointerdown', onPointer, true)
})
</script>

<template>
  <div ref="card" class="widget solat">
    <div class="top">
      <span class="head">SOLAT</span>
      <span v-if="day" class="hijri">{{ hijriText(day.hijri) }}</span>
    </div>

    <template v-if="loaded && !view">
      <p class="line">{{ problem || 'Prayer times in Malaysia, from JAKIM.' }}</p>
      <button v-if="problem" class="primary" type="button" @click="read(true)">Try again</button>
      <button v-else class="primary opens" type="button" @click="toggleGear">Choose a zone</button>
    </template>
    <p v-else-if="!view" class="line">Reading the times…</p>

    <template v-else>
      <div v-if="next" class="next">
        <b>{{ next.name }}</b>
        <span class="time">{{ next.time }}</span>
        <span class="left">{{ next.tomorrow ? 'tomorrow, ' : '' }}{{ leftWords(next.left) }}</span>
      </div>
      <dl v-if="day" class="times">
        <div v-for="r in rows" :key="r.key" :class="{ on: next?.key === r.key && !next.tomorrow, small: r.key === 'syuruk' }">
          <dt>{{ r.name }}</dt>
          <dd>{{ r.time }}</dd>
        </div>
      </dl>
      <p v-if="view.message" class="line note">{{ view.message }}</p>
      <button v-if="!day" class="primary" type="button" @click="read(true)">Try again</button>
      <button v-if="view.changed" class="moved opens" type="button" @click="toggleGear">JAKIM changed what {{ view.zone }} covers. Check your zone</button>
      <div class="foot">
        <span class="where" :title="where">{{ where }}</span>
        <a href="https://www.e-solat.gov.my/" target="_blank" rel="noopener noreferrer" title="Prayer times by JAKIM e-solat">JAKIM</a>
      </div>
    </template>

    <button v-if="view" class="gear opens" type="button" :class="{ on: gearOpen }" aria-label="Solat settings" title="Solat settings: zone and reminder" :aria-expanded="gearOpen" @click="toggleGear">
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h9M19 7h1M4 17h1M11 17h9" /><circle cx="16" cy="7" r="2.5" /><circle cx="8" cy="17" r="2.5" /></svg>
    </button>

    <Teleport to="body">
      <div v-if="gearOpen" class="solat-panel" role="dialog" aria-label="Solat settings" :style="{ top: `${panelAt.top}px`, left: `${panelAt.left}px` }">
        <span class="panel-head">ZONE<HelpTip block text="The zones and their times are JAKIM's. Only the zone's code is sent. A new zone that JAKIM does not list yet: type its code, like SGR07." /></span>
        <input ref="input" v-model="query" type="text" maxlength="60" placeholder="Search a town, a state or a code" aria-label="Search a zone" />
        <ul class="zones">
          <li v-if="extra">
            <button type="button" :disabled="!!saving" @click="choose(extra)"><b>{{ extra }}</b><span>{{ saving === extra ? 'Asking JAKIM…' : 'Not in the list. Ask JAKIM for it' }}</span></button>
          </li>
          <li v-for="z in found" :key="z.code">
            <button type="button" :class="{ on: z.code === view?.zone }" :aria-pressed="z.code === view?.zone" :disabled="!!saving" @click="choose(z.code)"><b>{{ z.code }} · {{ z.state }}</b><span>{{ z.places }}</span></button>
          </li>
        </ul>
        <p v-if="!found.length && !extra" class="hint">{{ zones.length ? 'No zone found. Try another town.' : 'Reading the zones…' }}</p>
        <template v-if="view">
          <span class="panel-head">REMIND ME, MINUTES BEFORE<HelpTip block text="A notification before Subuh, Zohor, Asar, Maghrib and Isyak while Castle is open. Its sound is in Settings > Alerts." /></span>
          <div class="minutes" role="group" aria-label="Minutes before each prayer">
            <button v-for="m in REMIND" :key="m" type="button" :class="{ on: view.remindMinutes === m }" :aria-pressed="view.remindMinutes === m" :disabled="!!saving" @click="save(view.zone, m)">{{ m || 'Off' }}</button>
          </div>
        </template>
        <p v-if="gearNote" class="hint bad" role="alert">{{ gearNote }}</p>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.solat {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 250px;
  padding: 14px 16px 10px;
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

.hijri {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-size: 11px;
  color: var(--text-dim);
}

.next {
  display: flex;
  flex-wrap: wrap;
  gap: 2px 10px;
  align-items: baseline;
}

.next b {
  font-size: 17px;
  font-weight: 500;
  color: var(--accent);
}

.next .time {
  font-size: 26px;
  line-height: 1.1;
  font-weight: 300;
  font-variant-numeric: tabular-nums;
}

.next .left {
  font-size: 12px;
  color: var(--text-dim);
}

.times {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 4px;
  margin: 0;
}

.times div {
  display: flex;
  gap: 6px;
  align-items: baseline;
  justify-content: space-between;
  padding: 4px 7px;
  border: 1px solid transparent;
  border-radius: 8px;
}

.times div.on {
  border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  background: color-mix(in srgb, var(--accent) 16%, transparent);
}

.times dt {
  font-size: 11px;
  color: var(--text-dim);
}

.times dd {
  margin: 0;
  font-size: 13px;
  font-variant-numeric: tabular-nums;
}

.times .small {
  opacity: 0.7;
}

.line {
  margin: 0;
  font-size: 13px;
  line-height: 1.4;
}

.note {
  font-size: 11px;
  color: var(--text-dim);
}

.foot {
  display: flex;
  gap: 10px;
  align-items: baseline;
  justify-content: space-between;
  margin-top: auto;
  font-size: 10px;
  color: var(--text-dim);
}

.where {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.foot a {
  flex: none;
  color: inherit;
  text-decoration: none;
}

.foot a:hover {
  text-decoration: underline;
}

.primary,
.moved {
  align-self: flex-start;
  padding: 5px 12px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--accent) 16%, transparent);
  color: var(--text);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}

.moved {
  text-align: left;
  border-color: color-mix(in srgb, var(--warn, #ffb37a) 60%, transparent);
}

.primary:hover,
.moved:hover {
  background: color-mix(in srgb, var(--accent) 30%, transparent);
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

.solat:hover .gear,
.solat:focus-within .gear,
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

<!-- the panel is teleported to the page, so it is styled outside this card's scope -->
<style>
.solat-panel {
  position: fixed;
  z-index: 60;
  display: flex;
  flex-direction: column;
  gap: 8px;
  box-sizing: border-box; /* toggleGear places it by this width */
  width: 320px;
  max-height: min(430px, calc(100vh - 16px));
  overflow: auto;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: var(--background, #0c1424);
  color: var(--text);
  box-shadow: 0 12px 36px rgba(0, 0, 0, 0.45);
  font-size: 12px;
}

/* a head with its (?): the bubble spans the panel's width under the head */
.solat-panel .panel-head {
  position: relative;
  display: flex;
  align-items: center;
  font-size: 10px;
  letter-spacing: 0.16em;
  color: var(--text-dim);
}

.solat-panel input {
  padding: 7px 9px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--text) 6%, transparent);
  color: var(--text);
  font: inherit;
}

.solat-panel .zones {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  gap: 4px;
  min-height: 60px;
  max-height: 210px;
  margin: 0;
  padding: 0;
  overflow: auto;
  list-style: none;
  scrollbar-width: var(--scrollbar-width);
  scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);
}

.solat-panel .zones button,
.solat-panel .minutes button {
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--accent) 10%, transparent);
  color: var(--text);
  font: inherit;
  cursor: pointer;
}

.solat-panel .zones button {
  display: flex;
  flex-direction: column;
  gap: 1px;
  width: 100%;
  padding: 6px 8px;
  text-align: left;
}

.solat-panel .zones b {
  font-weight: 500;
}

.solat-panel .zones span {
  font-size: 10.5px;
  color: var(--text-dim);
}

.solat-panel .minutes {
  display: flex;
  gap: 5px;
}

.solat-panel .minutes button {
  flex: 1;
  padding: 6px 0;
}

.solat-panel .zones button:hover:not(:disabled),
.solat-panel .minutes button:hover:not(:disabled) {
  background: color-mix(in srgb, var(--accent) 26%, transparent);
}

.solat-panel .zones button.on,
.solat-panel .minutes button.on {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 34%, transparent);
}

.solat-panel button:disabled {
  opacity: 0.55;
  cursor: default;
}

.solat-panel .hint {
  margin: 0;
  font-size: 11px;
  line-height: 1.45;
  color: var(--text-dim);
}

.solat-panel .hint.bad {
  color: var(--warn, #ffb37a);
}
</style>
