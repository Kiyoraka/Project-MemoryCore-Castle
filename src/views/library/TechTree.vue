<script setup>
// TECH TREE (Knowledge as Currency, Stage 2): the Library's books as chips on a circuit board, one
// tab per shelf. A chip's row comes only from what it needs first (components/techtree.js). Green is
// the member's, cyan is ready to research, dark with a padlock is waiting. RESEARCH spends the points
// on the Portfolio (the server alone spends), then the book downloads into My books with its bar.
// The tree is many makers' (rulers from Stage 4): nothing here assumes who made a book.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { spiralResearch, spiralTree } from '../../api/castle.js'
import { STATE_LABELS, edgesOf, placesOf, priceWords, researchState, shelfTabs, sizeWords, skyChips, skyKey, skyTab, techKindWords } from '../../components/techtree.js'

const props = defineProps({
  shelves: { type: Array, default: () => [] }, // the Spiral Library's shelves: [{ key, label }]
  query: { type: String, default: '' },
  stamp: { type: Number, default: 0 }, // Refresh on the bar
  focus: { type: Object, default: null }, // { ref, shelf } a book to open on
  sky: { type: Object, default: null }, // { ruler, group, room?, at } a planet of the Space tech sky opened here
})
const emit = defineEmits(['researched', 'sign-in', 'to-sky'])

const TAB_KEY = 'castle.library.tree.shelf'
const COL_W = 168
const ROW_H = 150
const CHIP = 96

const tree = ref({ researchOpen: false, balance: null, signedIn: false, books: [] })
const read = ref(false) // the books were read: only then does "sign in" mean anything
const loading = ref(false)
const problem = ref('')
const shelf = ref(remembered())
const chosen = ref(null) // ref of the chip in the panel
const asking = ref(false)
const researching = ref(false)
const progress = ref(null) // { received, total }
const brokenCovers = ref(new Set())
const skyAsked = ref('') // the smaller technology whose Research was pressed
let stopProgress = null

function remembered() {
  try {
    return localStorage.getItem(TAB_KEY) || ''
  } catch {
    return ''
  }
}
watch(shelf, (s) => {
  try {
    localStorage.setItem(TAB_KEY, s)
  } catch {
    // the tab still holds until Castle closes
  }
  chosen.value = null
  asking.value = false
  skyAsked.value = ''
})

const rooms = computed(() => (props.sky ? skyChips(props.sky.group) : []))
const onSky = computed(() => !!props.sky && shelf.value === skyKey(props.sky.ruler, props.sky.group))
const byRef = computed(() => new Map([...tree.value.books, ...rooms.value].map((b) => [b.ref, b])))
const tabs = computed(() => [...(props.sky ? [skyTab(props.sky.ruler, props.sky.group)] : []), ...shelfTabs(tree.value.books, props.shelves)])
const shown = computed(() => (onSky.value ? rooms.value : tree.value.books.filter((b) => b.shelf === shelf.value)))
const layout = computed(() => placesOf(shown.value))
const boardWidth = computed(() => Math.max(1, layout.value.width) * COL_W + 80)
const boardHeight = computed(() => Math.max(1, layout.value.height) * ROW_H + 40)
const words = computed(() => String(props.query).toLowerCase().split(/\s+/).filter(Boolean))

function centre(ref_) {
  const p = layout.value.places[ref_]
  if (!p) return null
  return { x: boardWidth.value / 2 + (p.col - (p.of - 1) / 2) * COL_W, y: 20 + p.row * ROW_H + CHIP / 2 }
}

// each line leaves the bottom of the book it needs, turns once at the half-row and enters the top
const traces = computed(() =>
  edgesOf(shown.value, layout.value.places).map(({ from, to }) => {
    const a = centre(from)
    const b = centre(to)
    const y1 = a.y + CHIP / 2 + 14
    const y2 = b.y - CHIP / 2 - 6
    const mid = y2 - 22
    const lit = ['owned', 'free'].includes(byRef.value.get(from)?.state)
    return { key: `${from}>${to}`, d: `M ${a.x} ${y1} V ${mid} H ${b.x} V ${y2}`, pads: [[a.x, mid], [b.x, mid]], lit }
  }),
)

const chips = computed(() =>
  shown.value.map((b) => {
    const c = centre(b.ref)
    const hay = `${b.title} ${b.subtitle ?? ''}`.toLowerCase()
    return { ...b, x: c.x - CHIP / 2, y: c.y - CHIP / 2, dim: words.value.length > 0 && !words.value.every((w) => hay.includes(w)) }
  }),
)

const picked = computed(() => (chosen.value ? byRef.value.get(chosen.value) : null))
const verdict = computed(() => researchState(picked.value, tree.value, byRef.value))
const percent = computed(() => (progress.value?.total ? Math.min(100, Math.round((progress.value.received / progress.value.total) * 100)) : 0))

async function load() {
  problem.value = ''
  loading.value = !tree.value.books.length
  try {
    tree.value = await spiralTree()
    read.value = true
    if (onSky.value) {
      // a planet opened here keeps its tab
    } else if (props.focus && byRef.value.has(props.focus.ref)) {
      openOn(props.focus.ref)
    } else if (!tabs.value.some((t) => t.key === shelf.value)) {
      // open on the first shelf that still has something to research
      const open = tabs.value.find((t) => tree.value.books.some((b) => b.shelf === t.key && ['available', 'locked'].includes(b.state)))
      shelf.value = (open ?? tabs.value[0])?.key ?? ''
    }
  } catch (e) {
    const said = String(e?.message ?? e)
    // a Portfolio without the tree's door yet (Stage 2 not live there) answers Not Found
    problem.value = /not found|404/i.test(said) ? 'The tech tree is not open on the Portfolio yet.' : said
    read.value = false
  } finally {
    loading.value = false
  }
}

function choose(b) {
  chosen.value = b.ref
  asking.value = false
}

async function research() {
  const book = picked.value
  if (!book || !verdict.value.can) return
  asking.value = false
  researching.value = true
  progress.value = { received: 0, total: 0 }
  problem.value = ''
  try {
    const done = await spiralResearch(book.ref)
    progress.value = { received: 1, total: 1 }
    emit('researched', done)
    await load()
  } catch (e) {
    problem.value = String(e?.message ?? e)
    await load() // a spend that went through still shows the book as owned
  } finally {
    researching.value = false
    setTimeout(() => (progress.value = null), 1200)
  }
}

function coverShown(b) {
  return b.coverUrl && !brokenCovers.value.has(b.coverUrl)
}
function coverFailed(b) {
  brokenCovers.value = new Set([...brokenCovers.value, b.coverUrl])
}

// open the board on one book: its shelf first, then the chip (after the shelf's watcher clears the choice)
function openOn(ref_) {
  shelf.value = byRef.value.get(ref_).shelf
  setTimeout(() => (chosen.value = ref_))
}

// a planet of the sky: its tab, and its room when the sky named one (search)
function openSky() {
  if (!props.sky) return
  shelf.value = skyKey(props.sky.ruler, props.sky.group)
  const room = props.sky.room ? `room:${props.sky.room}` : null
  setTimeout(() => (chosen.value = room && byRef.value.has(room) ? room : null))
}
watch(() => props.sky?.at, openSky, { immediate: true })

function researchSky(item) {
  skyAsked.value = item.id
}

watch(() => props.stamp, load)
watch(
  () => props.focus?.at,
  () => {
    if (props.focus && byRef.value.has(props.focus.ref)) openOn(props.focus.ref)
  },
)
onMounted(async () => {
  load()
  stopProgress = await listen('library-research-progress', (e) => {
    if (researching.value && e.payload?.ref === picked.value?.ref) progress.value = { received: e.payload.received, total: e.payload.total }
  })
})
onBeforeUnmount(() => stopProgress?.())
</script>

<template>
  <div class="tech">
    <nav class="tt-tabs" role="tablist" aria-label="Tech tree shelves">
      <button v-for="t in tabs" :key="t.key" role="tab" :aria-selected="shelf === t.key" :class="{ on: shelf === t.key }" @click="shelf = t.key">
        {{ t.label }}<span class="n">{{ t.count }}</span>
      </button>
      <button v-if="sky" class="tt-back" @click="emit('to-sky')">Back to the sky</button>
      <span class="spacer"></span>
      <span v-if="onSky" class="note">Made by {{ sky.ruler.name }}. Choose a room to see what you can research.</span>
      <span v-else-if="!read" class="note"></span>
      <span v-else-if="!tree.signedIn" class="note">Sign in with your Library card to research. <button class="link" @click="emit('sign-in')">Sign in</button></span>
      <span v-else-if="!tree.researchOpen" class="note">Research opens soon.</span>
    </nav>
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>

    <div class="tt-room">
      <section class="board" aria-label="Tech tree">
        <p v-if="loading" class="tt-empty">Reading the tree…</p>
        <p v-else-if="!shown.length && onSky" class="tt-empty">No rooms in this group yet.</p>
        <p v-else-if="!shown.length" class="tt-empty">{{ problem ? 'The books cannot be read right now.' : 'No books in the tree here yet.' }}</p>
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
            <span class="tt-face">
              <img v-if="coverShown(c)" :src="c.coverUrl" :alt="''" loading="lazy" @error="coverFailed(c)" />
              <span v-else class="initial">{{ (c.title ?? '?').trim().charAt(0) }}</span>
            </span>
            <span v-if="c.state === 'owned' || c.state === 'free'" class="badge tick" aria-hidden="true">✓</span>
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
        <span><i class="dot unpriced"></i>Not in the tree yet</span>
      </aside>
    </div>

    <section class="tt-panel" aria-live="polite">
      <template v-if="picked?.room">
        <span class="chip mini available">
          <span class="tt-face"><span class="initial">{{ (picked.title ?? '?').trim().charAt(0) }}</span></span>
        </span>
        <div class="facts">
          <strong>{{ picked.title }}</strong>
          <span class="tt-size">{{ picked.room.items.length }} {{ picked.room.items.length === 1 ? 'technology' : 'technologies' }} · by {{ sky.ruler.name }}</span>
        </div>
        <ul v-if="picked.room.items.length" class="tt-techs">
          <li v-for="t in picked.room.items" :key="t.id">
            <span class="tt-tech-name">{{ t.title }}</span>
            <span class="tt-size">{{ techKindWords(t) }}</span>
            <span class="price">◈ {{ priceWords(t.price) || 'No price yet' }}</span>
            <span v-if="skyAsked === t.id" class="why">Research arrives with the shelf. Nothing is charged.</span>
            <button v-else class="research small" :disabled="!priceWords(t.price)" @click="researchSky(t)">Research</button>
          </li>
        </ul>
        <span v-else class="why">Nothing made for this room yet.</span>
      </template>
      <template v-else-if="picked">
        <span class="chip mini" :class="picked.state">
          <span class="tt-face">
            <img v-if="coverShown(picked)" :src="picked.coverUrl" :alt="''" />
            <span v-else class="initial">{{ (picked.title ?? '?').trim().charAt(0) }}</span>
          </span>
        </span>
        <div class="facts">
          <strong>{{ picked.title }}</strong>
          <span v-if="priceWords(picked.pointsPrice)" class="price">◈ {{ priceWords(picked.pointsPrice) }}</span>
          <span class="tt-size">{{ picked.readingMinutes ? `${picked.readingMinutes} min read` : '' }}{{ picked.wordCount ? ` · ${picked.wordCount.toLocaleString('en-US')} words` : '' }}</span>
        </div>
        <div class="tt-bar">
          <template v-if="progress">
            <span class="tt-track"><span class="tt-fill" :style="{ width: `${percent}%` }"></span></span>
            <span class="pct">{{ percent }}%<template v-if="progress.total > 1"> · {{ sizeWords(progress.total) }}</template></span>
          </template>
          <span v-else class="why">{{ verdict.why || STATE_LABELS[picked.state] }}</span>
        </div>
        <span v-if="asking" class="ask">
          Spend {{ priceWords(picked.pointsPrice) }} on {{ picked.title }}?
          <button class="yes" @click="research">Yes</button>
          <button @click="asking = false">No</button>
        </span>
        <button v-else class="research" :disabled="!verdict.can || researching" @click="asking = true">{{ researching ? 'Researching…' : 'Research' }}</button>
      </template>
      <p v-else class="tt-empty">Choose a chip to see what it costs and what it needs.</p>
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
