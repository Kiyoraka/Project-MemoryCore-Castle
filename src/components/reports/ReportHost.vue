<script setup>
// Holds the pages about reports, and asks when Castle met a problem itself: the first time with a page that
// says what is sent and what never is, then as the member chose, with a small card or by itself. By itself
// waits some seconds in sight, so it can still be stopped before anything leaves.
import { computed, defineAsyncComponent, onBeforeUnmount, onMounted, ref } from 'vue'
import { onProblemMet, openUrl, reportOffer, reportPass, reportProblem } from '../../api/castle.js'
import BugIcon from './BugIcon.vue'
import { askingOf, sentLine } from './reports.js'
import { choose, load, openReports, readAccount, store } from './store.js'
import './reports.css'

const ReportSheet = defineAsyncComponent(() => import('./ReportSheet.vue'))
const ReportsPage = defineAsyncComponent(() => import('./ReportsPage.vue'))

const props = defineProps({
  room: { type: String, default: '' },
  rooms: { type: Array, default: () => [] },
  // the setup or Settings is open: nothing is asked over it
  quiet: { type: Boolean, default: false },
})

const COUNT_MS = 12_000
const LINGER_MS = 15_000
const AT_START_MS = 20_000
const LATER_MS = 60_000

const offer = ref(null)
// 'first', 'card', 'countdown' or 'told'
const asking = ref('')
const words = ref(false)
const sent = ref(null)
const problem = ref('')
const busy = ref(false)
let look
let timer
let stop
const vFocus = { mounted: (el) => el.focus({ preventScroll: true }) }
const covered = () => props.quiet || store.writing || store.listing || !!document.querySelector('[aria-modal="true"]')

function clear() {
  clearTimeout(timer)
  offer.value = null
  asking.value = ''
  words.value = false
  problem.value = ''
  busy.value = false
}

async function ask() {
  if (!store.here || asking.value) return
  if (covered()) return later(LATER_MS)
  const next = await reportOffer().catch(() => null)
  if (!next || asking.value) return
  await load()
  const way = askingOf(store.mode)
  if (!way) return
  offer.value = next
  asking.value = way
  if (way === 'countdown') timer = setTimeout(send, COUNT_MS)
}
function later(ms) {
  clearTimeout(look)
  look = setTimeout(ask, ms)
}

async function send() {
  if (!offer.value || busy.value) return
  clearTimeout(timer)
  busy.value = true
  problem.value = ''
  try {
    sent.value = await reportProblem(offer.value.fingerprint)
    clear()
    asking.value = 'told'
    timer = setTimeout(clear, LINGER_MS)
    await load()
  } catch (reason) {
    problem.value = String(reason)
    asking.value = 'card'
    busy.value = false
  }
}
async function pass() {
  const { fingerprint } = offer.value
  clear()
  await reportPass(fingerprint).catch(() => {})
}
async function first(mode) {
  await choose(mode).catch(() => {})
  if (mode === 'never') return pass()
  if (mode === 'ask') asking.value = 'card'
  else await send()
}
const heading = computed(() => offer.value?.draft.title ?? '')

onMounted(async () => {
  try {
    stop = await onProblemMet(() => later(1500))
  } catch {
    return // outside Castle's window
  }
  later(AT_START_MS)
})
onBeforeUnmount(() => {
  stop?.()
  clearTimeout(look)
  clearTimeout(timer)
})
</script>

<template>
  <ReportSheet v-if="store.writing" :room="room" :rooms="rooms" @close="store.writing = false" />
  <ReportsPage v-if="store.listing" @close="store.listing = false" />

  <Teleport to="body">
    <div v-if="asking === 'first'" class="rp veil" role="dialog" aria-modal="true" aria-label="Let Castle report problems by itself?" v-focus tabindex="-1" @keydown.esc.stop="clear(); later(LATER_MS)">
      <article class="first">
        <h2><BugIcon :size="30" /> Let Castle report problems by itself?</h2>
        <div class="two">
          <section class="yes">
            <h3>WHAT IS SENT</h3>
            <ul><li>The error</li><li>The room</li><li>Castle's version</li><li>Your computer's system</li></ul>
          </section>
          <section class="no">
            <h3>WHAT IS NEVER SENT</h3>
            <ul><li>Your chats</li><li>Your memory</li><li>Pictures</li><li>Names, emails and keys</li></ul>
          </section>
        </div>
        <section class="example">
          <h3>THIS ONE, WORD FOR WORD</h3>
          <pre>{{ heading }}

{{ offer.draft.body }}</pre>
        </section>
        <p class="quiet">Reports are public on GitHub, under your GitHub name. At most {{ store.aDay }} a day.</p>
        <div class="row">
          <button type="button" @click="first('never')">Not now</button>
          <button type="button" @click="first('ask')">Ask me each time</button>
          <button type="button" class="primary" :disabled="busy" @click="first('itself')">{{ busy ? 'Sending…' : 'Yes, by itself' }}</button>
        </div>
      </article>
    </div>
  </Teleport>

  <aside v-if="['card', 'countdown', 'told'].includes(asking)" class="rp card" :class="asking" role="status">
    <template v-if="asking === 'told'">
      <header><BugIcon :size="24" /><strong>{{ sentLine(sent) }}</strong><button type="button" class="x" aria-label="Close" @click="clear">×</button></header>
      <div class="row links">
        <button type="button" class="link" @click="clear(); openReports(sent.id)">See what was sent</button>
        <button v-if="sent.url" type="button" class="link" @click="openUrl(sent.url)">On GitHub</button>
      </div>
    </template>
    <template v-else>
      <header><BugIcon :size="24" /><strong>{{ asking === 'countdown' ? `Reporting: ${heading}` : heading }}</strong></header>
      <p v-if="problem" class="bad">{{ problem }}</p>
      <button type="button" class="link" :aria-expanded="words" @click="words = !words">{{ words ? 'Hide it' : 'See what is sent' }}</button>
      <pre v-if="words">{{ offer.draft.body }}</pre>
      <div v-if="asking === 'countdown'" class="row">
        <button type="button" :disabled="busy" @click="pass">{{ busy ? 'Sending…' : 'Do not send' }}</button>
      </div>
      <div v-else class="row">
        <button type="button" class="primary" :disabled="busy" @click="send">{{ busy ? 'Sending…' : 'Send' }}</button>
        <button type="button" :disabled="busy" @click="pass">Not now</button>
        <button type="button" :disabled="busy" @click="choose('itself').catch(() => {}); send()">Always send</button>
      </div>
      <i v-if="asking === 'countdown'" class="time" :style="{ animationDuration: `${COUNT_MS}ms` }" aria-hidden="true"></i>
    </template>
  </aside>
</template>

<style scoped>
.card {
  position: fixed;
  right: 24px;
  bottom: 24px;
  z-index: 65;
  display: flex;
  flex-direction: column;
  gap: 10px;
  width: 400px;
  max-width: calc(100vw - 48px);
  padding: 16px;
  overflow: hidden;
  border: 1px solid var(--warn);
  border-radius: 14px;
  background: var(--panel-background);
  -webkit-backdrop-filter: blur(var(--glass-blur, 12px)); backdrop-filter: blur(var(--glass-blur, 12px));
  box-shadow: 0 12px 34px rgba(0, 0, 0, 0.4);
  color: var(--text);
  font-size: 13.5px;
}
.card.countdown {
  border-color: var(--accent);
}
.card.told {
  border-color: var(--line);
  border-left: 4px solid var(--good);
}
.card header {
  display: flex;
  align-items: center;
  gap: 10px;
}
.card header strong {
  flex: 1;
  font-weight: 600;
}
.card header svg {
  flex: none;
  color: var(--warn);
}
.card.countdown header svg {
  color: var(--accent);
}
.card.told header svg {
  color: var(--good);
}
.card p {
  margin: 0;
}
.card .link {
  align-self: flex-start;
}
.rp .x {
  padding: 0 6px;
  border: 0;
  font-size: 18px;
  line-height: 1;
}
.row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.links {
  gap: 20px;
}
pre {
  max-height: 180px;
  margin: 0;
  padding: 10px 12px;
  overflow: auto;
  border: 1px solid var(--line);
  border-radius: 10px;
  font-family: ui-monospace, Consolas, monospace;
  font-size: 12px;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.time {
  position: absolute;
  bottom: 0;
  left: 0;
  width: 100%;
  height: 3px;
  background: var(--accent);
  transform-origin: left;
  animation: run linear both;
}
@keyframes run {
  to {
    transform: scaleX(0);
  }
}
.veil {
  outline: none;
  position: fixed;
  inset: 0;
  z-index: 100;
  display: grid;
  place-items: center;
  overflow: auto;
  background: rgba(6, 4, 20, 0.42);
  -webkit-backdrop-filter: blur(3px); backdrop-filter: blur(3px);
  color: var(--text);
  font-size: 14px;
}
.first {
  display: flex;
  flex-direction: column;
  gap: 16px;
  width: min(780px, calc(100vw - 48px));
  padding: 26px 30px;
  border: 1px solid var(--line);
  border-radius: 18px;
  background: var(--panel-background);
  -webkit-backdrop-filter: blur(var(--glass-blur, 12px)); backdrop-filter: blur(var(--glass-blur, 12px));
  box-shadow: 0 28px 80px rgba(0, 0, 0, 0.5);
}
.first h2 {
  display: flex;
  align-items: center;
  gap: 14px;
  margin: 0;
  font-size: 22px;
  font-weight: 600;
}
.first h2 svg {
  color: var(--accent);
}
.first p {
  margin: 0;
}
.two {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
}
.two section {
  padding: 14px 18px;
  border: 1px solid;
  border-radius: 12px;
}
.yes {
  border-color: var(--good) !important;
}
.yes h3 {
  color: var(--good);
}
.no {
  border-color: var(--bad) !important;
}
.no h3 {
  color: var(--bad);
}
.first ul {
  margin: 8px 0 0;
  padding: 0;
  list-style: none;
  line-height: 1.9;
}
.yes li::before {
  content: '✓  ';
  color: var(--good);
}
.no li::before {
  content: '✕  ';
  color: var(--bad);
}
.example h3 {
  margin-bottom: 8px;
}
.first .row button {
  flex: 1;
  padding: 11px;
}
</style>
