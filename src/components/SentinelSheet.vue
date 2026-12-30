<script setup>
// The Sentinel opened from its shield: the companion's sentence and Patrol now, what is open with
// its buttons (Fix, This is normal, Undo - each one the member's own click), what was settled,
// kept as normal or fixed, and the officer's log.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { onSentinelChanged, sentinelAlarmsSeen, sentinelClick, sentinelFindings, sentinelLog, sentinelPatrolNow, sentinelPatternOff, sentinelSiteSafe, sentinelSites, sentinelStatus, sentinelTest } from '../api/castle.js'
import { canMarkSafe, canSwitchOff, findingButtons, guardWords, moveLabel, networkLine, patrolAgo, patternLine, shieldLook, siteMarkLine } from './sentinel.js'

const emit = defineEmits(['settings'])
const status = ref(null)
const open = ref([])
const closed = ref([])
const log = ref('')
const busy = ref(0)
const said = ref('')
const problem = ref('')
const notesOpen = ref(false)
const closedOpen = ref(false)
const logOpen = ref(false)
let stop

const shown = computed(() => shieldLook(status.value))
const ready = computed(() => status.value?.supported && status.value?.on && status.value?.installed)
const alarms = computed(() => open.value.filter((f) => f.hint === 'alarm'))
const looks = computed(() => open.value.filter((f) => f.hint === 'look'))
const notes = computed(() => open.value.filter((f) => f.hint === 'note'))
const lastPatrol = computed(() => patrolAgo(status.value))

async function read() {
  try {
    status.value = await sentinelStatus()
    if (!status.value.problem) {
      open.value = await sentinelFindings(['open'])
      closed.value = await sentinelFindings(['settled', 'accepted', 'fixed'])
      sites.value = await sentinelSites().catch(() => ({ marks: [], patterns: [] }))
    }
    if (logOpen.value) log.value = await sentinelLog()
  } catch (reason) {
    problem.value = String(reason)
  }
}

// Test my guard's last answer
const guard = ref(null)

async function testGuard() {
  said.value = ''
  problem.value = ''
  guard.value = null
  busy.value = -2
  try {
    guard.value = guardWords(await sentinelTest())
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = 0
    read()
  }
}

async function patrolNow() {
  said.value = ''
  problem.value = ''
  busy.value = -1
  try {
    const done = await sentinelPatrolNow()
    said.value = done.line
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = 0
    read()
  }
}

async function press(finding, word) {
  said.value = ''
  problem.value = ''
  busy.value = finding.id
  try {
    said.value = await sentinelClick(finding.id, word)
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = 0
    read()
  }
}

// The Sites fold: her marks on websites and the patterns she learned
const sites = ref({ marks: [], patterns: [] })
const sitesOpen = ref(false)
const siteCount = computed(() => sites.value.marks.length + sites.value.patterns.length)

async function siteWord(key, run) {
  said.value = ''
  problem.value = ''
  busy.value = key
  try {
    await run()
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = 0
    read()
  }
}
const markSafe = (mark) => siteWord(`m:${mark.host}`, () => sentinelSiteSafe(mark.host))
const switchOff = (pattern) => siteWord(`p:${pattern.id}`, () => sentinelPatternOff(pattern.id))

async function toggleLog() {
  logOpen.value = !logOpen.value
  if (logOpen.value) log.value = await sentinelLog().catch(() => '')
}

const buttonText = (finding, word) => (word === 'fix' ? moveLabel(finding.fixMove) : word === 'accept' ? 'This is normal' : 'Undo')
const stateText = { settled: 'Settled', accepted: 'Normal', fixed: 'Fixed' }

onMounted(async () => {
  await read()
  sentinelAlarmsSeen().catch(() => {})
  stop = await onSentinelChanged(read)
})
onBeforeUnmount(() => stop?.())
</script>

<template>
  <div class="sentinel">
    <section class="head" :class="shown.look">
      <p class="line">{{ shown.line }}</p>
      <div class="row">
        <span class="when">{{ lastPatrol }}</span>
        <button v-if="ready" :disabled="busy !== 0 || status?.patrolling" @click="patrolNow">{{ busy === -1 || status?.patrolling ? 'On patrol…' : 'Patrol now' }}</button>
        <button v-if="ready" class="quiet" :disabled="busy !== 0 || status?.patrolling" title="The antivirus takes a harmless test file, the hand makes a practice block and undoes it, and the five-minute watch is checked. Up to three minutes." @click="testGuard">{{ busy === -2 ? 'Testing…' : 'Test my guard' }}</button>
        <button v-else-if="status?.supported" @click="emit('settings')">Set it up</button>
      </div>
      <div v-if="guard" class="guard" :class="{ holds: guard.verdict === 'Your guard holds.' }">
        <p class="verdict">{{ guard.verdict }}</p>
        <p v-for="line in guard.lines" :key="line" class="check">{{ line }}</p>
      </div>
      <p v-if="status?.supported" class="network">{{ networkLine(status) }}</p>
      <p v-if="said" class="said">{{ said }}</p>
      <p v-if="problem" class="problem">{{ problem }}</p>
    </section>

    <template v-if="status?.supported">
      <section v-for="group in [{ name: 'Alarms', list: alarms }, { name: 'Worth a look', list: looks }]" :key="group.name" class="group">
        <template v-if="group.list.length">
          <h3>{{ group.name }}</h3>
          <article v-for="f in group.list" :key="f.id" class="finding" :class="f.hint">
            <div class="title">{{ f.title }}</div>
            <div v-if="f.detail" class="detail">{{ f.detail }}</div>
            <div v-if="f.stateWhy" class="why">{{ f.stateWhy }}</div>
            <div class="buttons">
              <button v-for="word in findingButtons(f)" :key="word" :class="{ quiet: word !== 'fix' }" :disabled="busy !== 0" @click="press(f, word)">{{ buttonText(f, word) }}</button>
              <span class="seen">since {{ f.firstSeen }}</span>
            </div>
          </article>
        </template>
      </section>
      <p v-if="ready && !alarms.length && !looks.length" class="calm">Nothing needs you right now.</p>

      <section v-if="notes.length" class="group">
        <button class="fold" @click="notesOpen = !notesOpen">{{ notesOpen ? '▾' : '▸' }} {{ notes.length }} small note{{ notes.length === 1 ? '' : 's' }}</button>
        <template v-if="notesOpen">
          <article v-for="f in notes" :key="f.id" class="finding note">
            <div class="title">{{ f.title }}</div>
            <div v-if="f.detail" class="detail">{{ f.detail }}</div>
            <div class="buttons">
              <button v-for="word in findingButtons(f)" :key="word" class="quiet" :disabled="busy !== 0" @click="press(f, word)">{{ buttonText(f, word) }}</button>
            </div>
          </article>
        </template>
      </section>

      <section v-if="closed.length" class="group">
        <button class="fold" @click="closedOpen = !closedOpen">{{ closedOpen ? '▾' : '▸' }} Settled, normal and fixed ({{ closed.length }})</button>
        <template v-if="closedOpen">
          <article v-for="f in closed" :key="f.id" class="finding closed">
            <div class="title"><span class="chip">{{ stateText[f.state] }}</span> {{ f.title }}</div>
            <div v-if="f.stateWhy" class="why">{{ f.stateWhy }}</div>
            <div v-if="findingButtons(f).length" class="buttons">
              <button v-for="word in findingButtons(f)" :key="word" class="quiet" :disabled="busy !== 0" @click="press(f, word)">{{ buttonText(f, word) }}</button>
            </div>
          </article>
        </template>
      </section>

      <section v-if="siteCount" class="group">
        <button class="fold" @click="sitesOpen = !sitesOpen">{{ sitesOpen ? '▾' : '▸' }} Websites ({{ siteCount }})</button>
        <template v-if="sitesOpen">
          <article v-for="m in sites.marks" :key="m.host" class="finding site" :class="m.verdict">
            <div class="detail">{{ siteMarkLine(m) }}</div>
            <div v-if="canMarkSafe(m)" class="buttons">
              <button class="quiet" :disabled="busy !== 0" @click="markSafe(m)">Mark safe</button>
            </div>
          </article>
          <article v-for="p in sites.patterns" :key="p.id" class="finding site" :class="{ off: !p.active }">
            <div class="detail">{{ patternLine(p) }}</div>
            <div v-if="canSwitchOff(p)" class="buttons">
              <button class="quiet" :disabled="busy !== 0" @click="switchOff(p)">Switch off</button>
            </div>
          </article>
        </template>
      </section>

      <section class="group">
        <button class="fold" @click="toggleLog">{{ logOpen ? '▾' : '▸' }} The patrol log</button>
        <pre v-if="logOpen" class="log">{{ log || 'No patrol yet.' }}</pre>
      </section>
    </template>
  </div>
</template>

<style scoped>
.sentinel {
  display: flex;
  flex-direction: column;
  gap: 16px;
  max-width: 820px;
}
.head {
  padding: 14px 16px;
  border: 1px solid var(--line);
  border-left: 4px solid var(--good);
  border-radius: 12px;
  background: var(--widget-background);
}
.head.look {
  border-left-color: var(--warn);
}
.head.alarm {
  border-left-color: var(--bad);
}
.head.unset,
.head.away {
  border-left-color: var(--line);
}
.line {
  margin: 0 0 10px;
  font-size: 15px;
}
.row {
  display: flex;
  gap: 12px;
  align-items: center;
  justify-content: space-between;
}
.when,
.seen {
  color: var(--text-dim);
  font-size: 12px;
}
.said {
  margin: 10px 0 0;
  color: var(--good);
}
.guard {
  margin: 10px 0 0;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: 10px;
  font-size: 12.5px;
}
.guard.holds {
  border-color: var(--good);
}
.guard .verdict {
  margin: 0 0 4px;
  font-weight: 600;
}
.guard .check {
  margin: 2px 0 0;
  color: var(--text-dim);
}
.network {
  margin: 10px 0 0;
  color: var(--text-dim);
  font-size: 12.5px;
}
.problem {
  margin: 10px 0 0;
  color: var(--bad);
}
.group h3 {
  margin: 0 0 8px;
  font-size: 13px;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--text-dim);
}
.finding {
  margin-bottom: 8px;
  padding: 10px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--widget-background);
}
.finding.alarm {
  border-color: color-mix(in srgb, var(--bad) 55%, var(--line));
}
.finding.look {
  border-color: color-mix(in srgb, var(--warn) 45%, var(--line));
}
.finding.site.dangerous {
  border-color: color-mix(in srgb, var(--bad) 55%, var(--line));
}
.finding.site.suspicious {
  border-color: color-mix(in srgb, var(--warn) 45%, var(--line));
}
.finding.site.off {
  opacity: 0.6;
}
.title {
  font-weight: 600;
}
.detail,
.why {
  margin-top: 4px;
  color: var(--text-dim);
  font-size: 13px;
  overflow-wrap: anywhere;
}
.buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
  margin-top: 8px;
}
.calm {
  margin: 0;
  color: var(--text-dim);
}
.row button,
.buttons button {
  padding: 5px 12px;
  border: 1px solid var(--accent);
  border-radius: 8px;
  background: none;
  color: var(--text);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
}
.row .quiet,
.buttons .quiet {
  border-color: var(--line);
}
.row button:hover:not(:disabled),
.buttons button:hover:not(:disabled) {
  background: var(--hover);
}
.row button:disabled,
.buttons button:disabled {
  opacity: 0.5;
  cursor: default;
}
.row .when {
  margin-right: auto;
}
.fold {
  background: none;
  border: none;
  padding: 4px 0;
  color: var(--text-dim);
  cursor: pointer;
}
.fold:hover {
  color: var(--text);
}
.chip {
  margin-right: 6px;
  padding: 1px 8px;
  border: 1px solid var(--line);
  border-radius: 999px;
  font-size: 11px;
  font-weight: 400;
  color: var(--text-dim);
}
.log {
  max-height: 320px;
  overflow: auto;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--widget-background);
  font-size: 12px;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
</style>
