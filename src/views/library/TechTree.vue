<script setup>
// TECH TREE (Knowledge as Currency): Castle technology on a circuit board, never books (his word,
// Nov 28, E.148). Each tab is a group of a ruler - the member's own groups first, then a planet
// opened from the Space tech sky. A group's rooms are the chips, placed after the rooms they need
// first (components/techtree.js); a room's smaller technologies are researched from the panel.
// Research is buying and arrives with the Portfolio's shelf (Stage 4): until then it charges nothing.
import { computed, ref, watch } from 'vue'
import sampleSky from '../../spacetech/sample-universe.json'
import { readUniverse, universeFrom } from '../../spacetech/universe.js'
import { techUniverse } from '../../api/castle.js'
import { FROM_RULERS, MY_TECH, OFFER_WORDS, STATE_LABELS, landsIn, offerStates, researchButtons, skyResearch, edgesOf, myRuler, myTechGroups, placesOf, priceWords, skyChips, skyKey, techKindWords, treeTabs } from '../../components/techtree.js'
import { getSettings, myTech, openUrl, packInstallShelf, packResearchShelf, packsList, techInstall, techItems, techOfferSwitch, techOffersMine, techReport, techResearch, techStar, techStarArrangement, techStarCountry } from '../../api/castle.js'
import GlassSelect from '../../components/GlassSelect.vue'
import { countries, regionOf, starArrangement } from '../../components/star.js'
import OfferSheet from './OfferSheet.vue'
import SealCard from './SealCard.vue'

const props = defineProps({
  query: { type: String, default: '' },
  login: { type: String, default: '' }, // the GitHub login on the member's card: their ruler in the sky
  name: { type: String, default: '' }, // the card's public name (the real sky names a ruler by it)
  signedIn: { type: Boolean, default: false },
  ruler: { type: Object, default: null }, // the card's ruler block { is, how, score, needed } (Stage 4)
  sky: { type: Object, default: null }, // { ruler, group, room?, at } a planet of the Space tech sky opened here
  // false in an edition whose account does not hold `research` (edition.js canResearch): look, never buy or sell
  research: { type: Boolean, default: true },
  editionName: { type: String, default: '' },
})
const emit = defineEmits(['sign-in', 'to-sky'])

const TAB_KEY = 'castle.library.tree.tab'
const COL_W = 168
const ROW_H = 150
const CHIP = 96

// the same universe Space tech draws: the Portfolio's one read (the sample only in a developer build)
const universe = ref(readUniverse({ galaxies: [] }))
universeFrom(techUniverse, sampleSky, import.meta.env.DEV).then((got) => (universe.value = got.universe))
const mine = computed(() => myRuler(universe.value, props.login) ?? myRuler(universe.value, props.name))
// a ruler's tree opens on My tech: what they made in their own Castle, to offer (Stage 4)
const madeByMe = ref([])
// From rulers: every ruler's technology from the Portfolio; every member may research it
const rulerItems = ref([])
const treeNote = ref('')
const working = ref(null)
async function readRulerItems() {
  treeNote.value = ''
  rulerItems.value = props.signedIn ? await techItems().catch((e) => ((treeNote.value = String(e?.message ?? e)), [])) : []
}
watch(() => props.signedIn, readRulerItems, { immediate: true })
async function act(item, b) {
  working.value = item.id
  treeNote.value = ''
  try {
    if (b.act === 'report') {
      const r = await techReport(item.id)
      treeNote.value = r?.paused ? 'Reported. Enough buyers said so, so it is paused and Kiyo can refund it.' : 'Reported. Thank you.'
    } else if (b.act === 'money') {
      const r = await techResearch(item.id, 'money')
      if (r?.url) await openUrl(r.url)
      treeNote.value = 'Finish the payment in your browser, then press Install here.'
    } else {
      if (b.act === 'points') await techResearch(item.id, 'points')
      const where = await techInstall(item.id, item.kind, item.title)
      treeNote.value = `${item.title} is installed in ${landsIn(item.kind)} (${where}).`
    }
    await readRulerItems()
  } catch (e) {
    treeNote.value = String(e?.message ?? e)
  } finally {
    working.value = null
  }
}

// My tech: for a ruler the card names (founder, score 100, or his hand)
const isRuler = computed(() => !!props.ruler?.is)
const tabs = computed(() => [
  ...(isRuler.value && props.research ? [{ key: MY_TECH, label: 'My tech', count: madeByMe.value.length }] : []),
  ...(props.signedIn ? [{ key: FROM_RULERS, label: 'From rulers', count: rulerItems.value.length }] : []),
  ...treeTabs(mine.value, props.sky),
])
const onFromRulers = computed(() => tab.value === FROM_RULERS && props.signedIn)
const onMyTech = computed(() => tab.value === MY_TECH && isRuler.value && props.research)
// the one line an edition that only looks shows where the buttons would be
const lookOnly = computed(() => `Browsing only in ${props.editionName || 'this Castle'}.`)
const rulerLine = computed(() => (props.ruler?.how === 'hand' ? 'Made a ruler by Kiyo.' : props.ruler?.how === 'founder' ? 'The founder.' : props.ruler?.is ? 'A ruler by score.' : ''))
const offers = ref({})
const offerNote = ref('')
const myGroups = computed(() => myTechGroups(madeByMe.value, offers.value))
async function readOffers() {
  offerNote.value = ''
  offers.value = isRuler.value ? offerStates(await techOffersMine().catch((e) => ((offerNote.value = String(e?.message ?? e)), []))) : {}
}
async function switchOffer(t, on) {
  offerNote.value = ''
  await techOfferSwitch(t.offerId, on).catch((e) => (offerNote.value = String(e?.message ?? e)))
  await readOffers()
}
const offering = ref(null) // the item whose offer sheet is open
async function readMine() {
  madeByMe.value = isRuler.value ? await myTech().catch(() => []) : []
  await readOffers()
  if (isRuler.value) await readStar()
}

// the star (Stage 5): the country the ruler declares, pre-filled from this computer's own region; their
// groups sent each time My tech opens
const COUNTRIES = countries(navigator.language || 'en')
const countryOptions = [{ value: '', label: 'Wanderers (no country)' }, ...COUNTRIES.map((c) => ({ value: c.code, label: c.name }))]
const country = ref('')
const countrySaved = ref(true)
const starNote = ref('')
async function readStar() {
  starNote.value = ''
  const star = await techStar().catch(() => null)
  if (star && typeof star.country === 'string' && (star.country || star.savedAt)) {
    country.value = star.country
    countrySaved.value = true
  } else {
    country.value = regionOf([Intl.DateTimeFormat().resolvedOptions().locale, ...(navigator.languages ?? [])])
    countrySaved.value = !country.value
  }
  const settings = await getSettings().catch(() => null)
  const packs = await packsList().catch(() => [])
  techStarArrangement(starArrangement(settings?.roomGroups ?? {}, packs.map((p) => ({ id: `pack-${p.id}`, label: p.room?.label || p.name, group: p.room?.group })))).catch(() => {})
}
async function saveCountry(code) {
  country.value = code
  starNote.value = ''
  try {
    const saved = await techStarCountry(code)
    countrySaved.value = true
    starNote.value = saved?.label ? `Your star shines in ${saved.label}.` : 'Your star wanders with the Wanderers.'
  } catch (e) {
    starNote.value = String(e?.message ?? e)
  }
}
watch(isRuler, readMine, { immediate: true })
const tab = ref(remembered())
const chosen = ref(null) // ref of the chip in the panel
const asked = ref('') // the smaller technology whose Research was pressed

function remembered() {
  try {
    return localStorage.getItem(TAB_KEY) || ''
  } catch {
    return ''
  }
}
watch(tab, (t) => {
  try {
    localStorage.setItem(TAB_KEY, t)
  } catch {
    // the tab still holds until Castle closes
  }
  chosen.value = null
  asked.value = ''
})
// a remembered tab that is gone (signed out, another ruler) falls back to the first
watch(
  tabs,
  (list) => {
    if (!list.some((t) => t.key === tab.value)) tab.value = list[0]?.key ?? ''
  },
  { immediate: true },
)

const current = computed(() => tabs.value.find((t) => t.key === tab.value) ?? null)
const shown = computed(() => (current.value ? skyChips(current.value.group) : []))
const byRef = computed(() => new Map(shown.value.map((c) => [c.ref, c])))
const layout = computed(() => placesOf(shown.value))
const boardWidth = computed(() => Math.max(1, layout.value.width) * COL_W + 80)
const boardHeight = computed(() => Math.max(1, layout.value.height) * ROW_H + 40)
const words = computed(() => String(props.query).toLowerCase().split(/\s+/).filter(Boolean))

function centre(ref_) {
  const p = layout.value.places[ref_]
  if (!p) return null
  return { x: boardWidth.value / 2 + (p.col - (p.of - 1) / 2) * COL_W, y: 20 + p.row * ROW_H + CHIP / 2 }
}

// each line leaves the bottom of the room it needs, turns once at the half-row and enters the top
const traces = computed(() =>
  edgesOf(shown.value, layout.value.places).map(({ from, to }) => {
    const a = centre(from)
    const b = centre(to)
    const y1 = a.y + CHIP / 2 + 14
    const y2 = b.y - CHIP / 2 - 6
    const mid = y2 - 22
    const lit = byRef.value.get(from)?.state === 'owned'
    return { key: `${from}>${to}`, d: `M ${a.x} ${y1} V ${mid} H ${b.x} V ${y2}`, pads: [[a.x, mid], [b.x, mid]], lit }
  }),
)

const chips = computed(() =>
  shown.value.map((c) => {
    const at = centre(c.ref)
    const hay = `${c.title} ${c.subtitle ?? ''}`.toLowerCase()
    return { ...c, x: at.x - CHIP / 2, y: at.y - CHIP / 2, dim: words.value.length > 0 && !words.value.every((w) => hay.includes(w)) }
  }),
)

const picked = computed(() => (chosen.value ? byRef.value.get(chosen.value) : null))

function choose(c) {
  chosen.value = c.ref
  asked.value = ''
}

// a planet of the sky: its tab, and its room when the sky named one (search)
function openSky() {
  if (!props.sky) return
  tab.value = skyKey(props.sky.ruler, props.sky.group)
  const room = props.sky.room ? `room:${props.sky.room}` : null
  setTimeout(() => (chosen.value = room && byRef.value.has(room) ? room : null))
}
watch(() => props.sky?.at, openSky, { immediate: true })

// Research from the sky's tree (Stage 5): his packs through the shelf, a ruler's things through the tree
const researchNote = ref('')
async function research(item) {
  const r = skyResearch(item)
  asked.value = item.id
  researchNote.value = ''
  try {
    if (r.how === 'pack') {
      await (item.price ? packResearchShelf(r.id) : packInstallShelf(r.id))
      researchNote.value = `${item.title} is installed. Its room is in APPS.`
    } else if (r.how === 'money') {
      const answer = await techResearch(r.id, 'money')
      if (answer?.url) await openUrl(answer.url)
      researchNote.value = 'Finish the payment in your browser, then install it from From rulers.'
    } else {
      await techResearch(r.id, 'points')
      const where = await techInstall(r.id, item.kind, item.title)
      researchNote.value = `${item.title} is installed in ${landsIn(item.kind)} (${where}).`
    }
  } catch (e) {
    researchNote.value = String(e?.message ?? e)
  } finally {
    asked.value = ''
  }
}
</script>

<template>
  <div class="tech">
    <nav class="tt-tabs" role="tablist" aria-label="Tech tree groups">
      <button v-for="t in tabs" :key="t.key" role="tab" :aria-selected="tab === t.key" :class="{ on: tab === t.key }" @click="tab = t.key">
        {{ mine && t.ruler === mine ? t.group.label : t.label }}<span class="n">{{ t.count }}</span>
      </button>
      <button class="tt-back" @click="emit('to-sky')">{{ sky ? 'Back to the sky' : 'Open the sky' }}</button>
      <span class="spacer"></span>
      <span v-if="current?.ruler" class="note">{{ current.ruler === mine ? 'Your technology.' : `Made by ${current.ruler.name}.` }} Choose a room to see what you can research.<template v-if="universe.sample"> (Sample sky)</template></span>
    </nav>

    <section v-if="onMyTech" class="my-tech" aria-label="My tech">
      <p v-if="rulerLine" class="tt-empty">{{ rulerLine }}</p>
      <SealCard />
      <div class="my-country">
        <span class="tt-size">Your country in the sky</span>
        <GlassSelect :model-value="country" :options="countryOptions" aria-label="Your country" @update:model-value="saveCountry" />
        <button v-if="!countrySaved" class="research small" @click="saveCountry(country)">Keep {{ country ? (COUNTRIES.find((c) => c.code === country)?.name ?? country) : 'Wanderers' }}</button>
        <span v-if="starNote" class="tt-size">{{ starNote }}</span>
      </div>
      <p v-if="!myGroups.length" class="tt-empty">Nothing of your own yet. Themes, worlds, skills and workflows you make in Castle show here, ready to offer.</p>
      <div v-for="g in myGroups" :key="g.kind" class="my-kind">
        <h4>{{ g.label }}</h4>
        <ul>
          <li v-for="t in g.items" :key="t.id" class="my-item">
            <span class="my-title">{{ t.title }}</span>
            <span class="tt-size">{{ t.line || techKindWords(t) }}</span>
            <span class="my-state" :class="t.state">{{ OFFER_WORDS[t.state] }}</span>
            <button v-if="t.state === 'private' || t.state === 'rejected'" class="research small" @click="offering = t">{{ t.state === 'rejected' ? 'Offer again' : 'Offer' }}</button>
            <button v-else-if="t.state === 'approved'" class="research small" @click="switchOffer(t, true)">Put on sale</button>
            <button v-else-if="t.state === 'sale'" class="research small" @click="switchOffer(t, false)">Take off sale</button>
            <span v-else class="tt-size">{{ t.state === 'paused' ? 'Paused by reports' : 'Waiting for Kiyo' }}</span>
            <span v-if="t.note" class="tt-size my-note">{{ t.note }}</span>
          </li>
        </ul>
      </div>
      <OfferSheet v-if="offering" :key="`${offering.kind}:${offering.id}`" :item="offering" @close="offering = null" @sent="readOffers" />
      <p v-if="offerNote" class="tt-empty" role="status">{{ offerNote }}</p>
      <p class="tt-empty">Everything starts private. You set the price, Kiyo reviews it, then it goes on sale.</p>
    </section>
    <section v-else-if="onFromRulers" class="my-tech" aria-label="From rulers">
      <p v-if="!rulerItems.length && !treeNote" class="tt-empty">No ruler has technology on offer yet.</p>
      <ul class="my-kind">
        <li v-for="t in rulerItems" :key="t.id" class="my-item">
          <span class="my-title">{{ t.title }}</span>
          <span class="tt-size">{{ techKindWords(t) }} · by {{ t.seller?.name ?? 'a ruler' }}{{ t.audience === 'rulers' ? ' · rulers only' : '' }}</span>
          <span class="my-state" :class="{ sale: t.owned }">{{ t.owned ? 'Yours' : t.locked ? 'Locked' : t.gift ? 'Free' : 'For research' }}</span>
          <span v-if="research" class="tt-buttons">
            <button v-for="b in researchButtons(t)" :key="b.act" class="research small" :disabled="working === t.id" @click="act(t, b)">{{ working === t.id ? '…' : b.label }}</button>
          </span>
          <span v-if="t.words" class="tt-size my-note">{{ t.words }}</span>
        </li>
      </ul>
      <p v-if="!research && rulerItems.length" class="tt-empty">{{ lookOnly }}</p>
      <p v-if="treeNote" class="tt-empty" role="status">{{ treeNote }}</p>
    </section>
    <div v-else class="tt-room">
      <section class="board" aria-label="Tech tree">
        <p v-if="!tabs.length && !signedIn" class="tt-empty">Sign in with your Library card to see your technology. <button class="link" @click="emit('sign-in')">Sign in</button></p>
        <p v-else-if="!tabs.length" class="tt-empty">Your technology shows here once you are a ruler with your GitHub linked. Open a planet in the sky to research another ruler's.</p>
        <p v-else-if="!shown.length" class="tt-empty">No rooms in this group yet.</p>
        <div v-else class="plane" :style="{ width: `${boardWidth}px`, height: `${boardHeight}px` }">
          <svg class="traces" :width="boardWidth" :height="boardHeight" aria-hidden="true">
            <g v-for="t in traces" :key="t.key" :class="{ lit: t.lit }">
              <path :d="t.d" />
              <circle v-for="(p, i) in t.pads" :key="i" :cx="p[0]" :cy="p[1]" r="3" />
            </g>
          </svg>
          <button
            v-for="c in chips"
            :key="c.ref"
            class="chip"
            :class="[c.state, { chosen: chosen === c.ref, dim: c.dim }]"
            :style="{ left: `${c.x}px`, top: `${c.y}px` }"
            :title="`${c.title} - ${STATE_LABELS[c.state] ?? c.state}`"
            @click="choose(c)"
          >
            <span class="tt-face"><span class="initial">{{ (c.title ?? '?').trim().charAt(0) }}</span></span>
            <span v-if="c.state === 'owned'" class="badge tick" aria-hidden="true">✓</span>
            <span v-else-if="c.state === 'locked'" class="badge lock" aria-hidden="true">🔒</span>
            <span class="tt-name">{{ c.title }}</span>
          </button>
        </div>
        <svg class="tt-castle" viewBox="0 0 200 260" aria-hidden="true">
          <path d="M20 260 V170 H40 V150 L50 135 L60 150 V170 H80 V110 H70 L100 40 L130 110 H120 V170 H140 V150 L150 135 L160 150 V170 H180 V260" />
          <path d="M100 40 V18 L118 24 L100 30" />
          <path d="M92 130 h16 v22 h-16 z M44 190 h12 v16 h-12 z M144 190 h12 v16 h-12 z M88 260 V220 a12 12 0 0 1 24 0 V260" />
        </svg>
      </section>

      <aside class="legend" aria-label="Legend">
        <span><i class="dot owned"></i>Yours</span>
        <span><i class="dot available"></i>Ready</span>
        <span><i class="dot locked"></i>Waiting</span>
      </aside>
    </div>

    <section class="tt-panel" aria-live="polite">
      <template v-if="picked">
        <span class="chip mini available">
          <span class="tt-face"><span class="initial">{{ (picked.title ?? '?').trim().charAt(0) }}</span></span>
        </span>
        <div class="facts">
          <strong>{{ picked.title }}</strong>
          <span class="tt-size">{{ picked.room.items.length }} {{ picked.room.items.length === 1 ? 'technology' : 'technologies' }} <template v-if="current?.ruler"> · by {{ current.ruler.name }}</template></span>
        </div>
        <ul v-if="picked.room.items.length" class="tt-techs">
          <li v-for="t in picked.room.items" :key="t.id">
            <span class="tt-tech-name">{{ t.title }}</span>
            <span class="tt-size">{{ techKindWords(t) }}</span>
            <span class="price">◈ {{ priceWords(t.price) || 'No price yet' }}</span>
            <button v-if="research" class="research small" :disabled="asked === t.id || !signedIn" :title="t.audience === 'rulers' ? 'For rulers only' : ''" @click="research(t)">{{ asked === t.id ? '…' : skyResearch(t).label }}{{ t.audience === 'rulers' ? ' · rulers' : '' }}</button>
          </li>
        </ul>
        <span v-else class="why">Nothing made for this room yet.</span>
        <span v-if="!research && picked.room.items.length" class="why">{{ lookOnly }}</span>
        <span v-if="researchNote" class="why" role="status">{{ researchNote }}</span>
      </template>
      <p v-else class="tt-empty">Choose a room to see its technology, what it costs and what it needs.</p>
    </section>
  </div>
</template>

<style scoped>
.tech {
  --board: #04110d;
  --trace: #b98a2a;
  --trace-lit: #f2c14e;
  --owned: #37e38a;
  --ready: #36c8ff;
  --waiting: #5f6b73;
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-height: 0;
  flex: 1;
}
.tt-tabs {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.tt-tabs button {
  padding: 6px 16px;
  border: 1px solid color-mix(in srgb, var(--ready) 40%, var(--line));
  border-radius: 6px;
  clip-path: polygon(10px 0, 100% 0, calc(100% - 10px) 100%, 0 100%);
  background: rgba(4, 17, 13, 0.6);
  color: var(--text);
  font: inherit;
  font-size: 12px;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  cursor: pointer;
}
.tt-tabs button.on {
  background: color-mix(in srgb, var(--ready) 28%, var(--board));
  border-color: var(--ready);
  color: #e8fbff;
  box-shadow: 0 0 14px color-mix(in srgb, var(--ready) 45%, transparent);
}
.tt-tabs .n {
  margin-left: 8px;
  opacity: 0.6;
}
.spacer {
  flex: 1;
}
.note {
  font-size: 13px;
  color: var(--text-dim);
}
.link {
  border: 0;
  background: none;
  color: var(--accent);
  font: inherit;
  cursor: pointer;
  text-decoration: underline;
}
.tt-room {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 170px;
  gap: 12px;
  flex: 1;
  min-height: 0;
}
.board {
  position: relative;
  overflow: auto;
  border: 1px solid color-mix(in srgb, var(--trace) 55%, transparent);
  border-radius: 14px;
  background:
    radial-gradient(circle at 30% 20%, rgba(55, 227, 138, 0.07), transparent 60%),
    repeating-linear-gradient(90deg, rgba(55, 227, 138, 0.05) 0 1px, transparent 1px 46px),
    repeating-linear-gradient(0deg, rgba(55, 227, 138, 0.05) 0 1px, transparent 1px 46px),
    var(--board);
  box-shadow: inset 0 0 0 1px rgba(242, 193, 78, 0.12), inset 0 0 40px rgba(0, 0, 0, 0.6);
}
/* the tree sits in the middle of the board (his word, Nov 28); a big tree still scrolls from its top-left */
.board {
  display: flex;
}
.plane {
  position: relative;
  flex: none;
  margin: auto;
  z-index: 1;
}
.traces {
  position: absolute;
  inset: 0;
  overflow: visible;
}
.traces path {
  fill: none;
  stroke: var(--trace);
  stroke-width: 2;
  opacity: 0.55;
}
.traces circle {
  fill: var(--trace);
  opacity: 0.7;
}
.traces .lit path {
  stroke: var(--trace-lit);
  opacity: 1;
  filter: drop-shadow(0 0 4px rgba(242, 193, 78, 0.7));
}
.traces .lit circle {
  fill: #7ff0ff;
  opacity: 1;
}
.tt-castle {
  position: absolute;
  right: 18px;
  bottom: 0;
  width: 220px;
  height: 286px;
  fill: none;
  stroke: rgba(55, 227, 138, 0.22);
  stroke-width: 1.4;
  pointer-events: none;
}
.chip {
  --glow: var(--waiting);
  position: absolute;
  width: 96px;
  height: 96px;
  padding: 0;
  border: 2px solid var(--glow);
  border-radius: 12px;
  background: linear-gradient(160deg, color-mix(in srgb, var(--glow) 18%, #061612), #050c0b);
  box-shadow: 0 0 16px color-mix(in srgb, var(--glow) 45%, transparent);
  color: var(--text);
  cursor: pointer;
  transition: transform 0.15s ease, box-shadow 0.15s ease, opacity 0.15s ease;
}
/* the pins down each side */
.chip::before,
.chip::after {
  content: '';
  position: absolute;
  top: 14px;
  bottom: 14px;
  width: 6px;
  background: repeating-linear-gradient(180deg, var(--trace-lit) 0 4px, transparent 4px 9px);
  opacity: 0.8;
}
.chip::before {
  left: -8px;
}
.chip::after {
  right: -8px;
}
.chip.owned,
.chip.free {
  --glow: var(--owned);
}
.chip.available {
  --glow: var(--ready);
}
.chip.unpriced,
.chip.signin {
  --glow: #3d4a52;
  opacity: 0.75;
}
.chip.locked .tt-face {
  filter: grayscale(0.85) brightness(0.6);
}
.chip:hover,
.chip.chosen {
  transform: translateY(-2px) scale(1.04);
  box-shadow: 0 0 26px color-mix(in srgb, var(--glow) 70%, transparent);
}
.chip.chosen {
  outline: 2px solid color-mix(in srgb, var(--glow) 60%, white);
  outline-offset: 4px;
}
.chip.dim {
  opacity: 0.25;
}
.tt-face {
  position: absolute;
  inset: 10px;
  display: grid;
  place-items: center;
  overflow: hidden;
  border-radius: 6px;
}
.tt-face img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.initial {
  font-size: 34px;
  font-weight: 600;
  color: color-mix(in srgb, var(--glow) 80%, white);
  text-shadow: 0 0 12px var(--glow);
}
.badge {
  position: absolute;
  right: -6px;
  bottom: -6px;
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  font-size: 12px;
}
.tick {
  background: var(--owned);
  color: #03140b;
  font-weight: 700;
}
.lock {
  background: #1b2328;
  border: 1px solid var(--waiting);
}
.tt-name {
  position: absolute;
  top: calc(100% + 8px);
  left: 50%;
  transform: translateX(-50%);
  width: 150px;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  line-height: 1.3;
  color: color-mix(in srgb, var(--glow) 55%, var(--text));
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.legend {
  display: flex;
  flex-direction: column;
  gap: 14px;
  align-self: start;
  padding: 16px;
  border: 1px solid color-mix(in srgb, var(--trace) 55%, transparent);
  border-radius: 14px;
  background: rgba(4, 17, 13, 0.85);
  font-size: 12px;
  letter-spacing: 0.1em;
  text-transform: uppercase;
}
.dot {
  display: inline-block;
  width: 12px;
  height: 12px;
  margin-right: 10px;
  border-radius: 50%;
  vertical-align: -1px;
}
.dot.owned {
  background: var(--owned);
  box-shadow: 0 0 8px var(--owned);
}
.dot.available {
  background: var(--ready);
  box-shadow: 0 0 8px var(--ready);
}
.dot.locked {
  background: var(--waiting);
}
.dot.unpriced {
  border: 1px solid #3d4a52;
}
.tt-panel {
  display: flex;
  align-items: center;
  gap: 22px;
  min-height: 92px;
  padding: 12px 20px;
  border: 1px solid color-mix(in srgb, var(--ready) 45%, transparent);
  border-radius: 14px;
  background: rgba(4, 17, 13, 0.9);
}
.chip.mini {
  position: relative;
  flex: none;
  width: 64px;
  height: 64px;
  cursor: default;
}
.chip.mini .tt-face {
  inset: 7px;
}
.chip.mini .initial {
  font-size: 24px;
}
.facts {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 180px;
}
.facts strong {
  font-size: 15px;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}
.price {
  color: var(--trace-lit);
  font-size: 13px;
}
.tt-size {
  color: var(--text-dim);
  font-size: 12px;
}
.tt-bar {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}
.tt-track {
  flex: 1;
  height: 12px;
  border: 1px solid color-mix(in srgb, var(--ready) 50%, transparent);
  border-radius: 999px;
  overflow: hidden;
}
.tt-fill {
  display: block;
  height: 100%;
  background: linear-gradient(90deg, #7b5cff, #b9a6ff);
  transition: width 0.2s ease;
}
.pct {
  font-variant-numeric: tabular-nums;
  font-size: 13px;
}
.why {
  color: var(--text-dim);
  font-size: 13px;
}
.research {
  min-width: 170px;
  padding: 12px 22px;
  border: 1px solid var(--trace-lit);
  border-radius: 8px;
  background: linear-gradient(180deg, #e4b04a, #a8771f);
  color: #1d1300;
  font: inherit;
  font-weight: 700;
  letter-spacing: 0.16em;
  text-transform: uppercase;
  cursor: pointer;
  box-shadow: 0 0 18px rgba(242, 193, 78, 0.35);
}
.research:disabled {
  filter: grayscale(0.9) brightness(0.6);
  cursor: default;
  box-shadow: none;
}
.my-tech {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 16px;
  border: 1px solid color-mix(in srgb, var(--trace) 55%, transparent);
  border-radius: 14px;
  background: var(--board);
  overflow-y: auto;
  flex: 1;
}
.my-kind h4 {
  margin: 0 0 8px;
  color: var(--trace-lit);
  font-size: 12px;
  letter-spacing: 0.16em;
  text-transform: uppercase;
}
.my-kind ul {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 0;
  padding: 0;
  list-style: none;
}
.my-item {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr) 100px 110px;
  align-items: center;
  gap: 12px;
  padding: 8px 10px;
  border-bottom: 1px solid color-mix(in srgb, var(--ready) 14%, transparent);
}
.my-title {
  font-size: 14px;
}
.my-state {
  padding: 2px 10px;
  border: 1px solid var(--waiting);
  border-radius: 99px;
  color: var(--text-dim);
  font-size: 11px;
  text-align: center;
}
.my-state.sale {
  border-color: var(--owned);
  color: var(--owned);
}
.my-country {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}
.tt-buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.my-note {
  grid-column: 1 / -1;
}
.my-state.review {
  border-color: var(--ready);
  color: var(--ready);
}
.tt-techs {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 168px;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  list-style: none;
}
.tt-techs li {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 150px 120px 150px;
  align-items: center;
  gap: 12px;
  padding: 4px 0;
  border-bottom: 1px solid color-mix(in srgb, var(--ready) 14%, transparent);
}
.tt-tech-name {
  font-size: 14px;
  letter-spacing: 0.04em;
}
.research.small {
  min-width: 0;
  padding: 6px 14px;
  font-size: 12px;
  letter-spacing: 0.12em;
}
.tt-back {
  border-style: dashed !important;
}
.ask {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
}
.ask button {
  padding: 6px 14px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: none;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
.ask .yes {
  border-color: var(--trace-lit);
  color: var(--trace-lit);
}
.tt-empty {
  margin: 0;
  padding: 18px;
  font-size: 13px;
  color: var(--text-dim);
}
.problem {
  margin: 0;
  font-size: 13px;
  color: var(--warn);
}
@media (max-width: 1000px) {
  .tt-room {
    grid-template-columns: minmax(0, 1fr);
  }
  .legend {
    flex-direction: row;
    flex-wrap: wrap;
  }
}
</style>
