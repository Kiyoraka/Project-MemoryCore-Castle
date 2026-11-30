<script setup>
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { devRunInfo, devRunPlan, devRunRestart, devRunStart, devRunStop, onDevRunExit, onDevRunOutput } from '../../api/castle.js'
import { devOpenLink } from '../../api/devgit.js'
import { keepTail } from './mobile.js'
import { browserLink, canRun, endedLine, phoneLine, sourceLine } from './devrun.js'

// A DEV tab's Run panel: the project's own dev server in a console of its own, apart from the
// companion's session. The command comes from the project's files or the member types it; a found
// command asks once before its first run. Stop ends only what this panel started.
const props = defineProps({
  // the DEV tab's slot
  index: { type: Number, required: true },
  // the panel is showing
  shown: { type: Boolean, default: false },
  // this tab's live servers (LiveServers' match of ports to tabs), for Open in browser
  servers: { type: Array, default: () => [] },
})
// `phone`: a Flutter or Android project's line asks the tab to open its Phone panel
const emit = defineEmits(['phone'])

const plan = ref(null)
const command = ref('')
const run = ref({ running: false, command: '' })
// a running server is busy work: Update by itself never restarts Castle under it (busy.js)
const tellBusy = (on) => window.dispatchEvent(new CustomEvent('castle-dev-busy', { detail: { slot: props.index, busy: on, what: 'run' } }))
watch(() => run.value.running, (on) => tellBusy(!!on), { immediate: true })
onBeforeUnmount(() => tellBusy(false))
const lines = ref([])
const linesBox = ref(null)
const problem = ref('')
// a found command's question, waiting for the member's yes; `again` = it came from Restart
const asking = ref(null)
const working = ref(false)
const stops = []

const link = computed(() => browserLink(props.servers))
const phone = computed(() => phoneLine(plan.value?.found))
const source = computed(() => sourceLine(plan.value, command.value))
const ready = computed(() => canRun(command.value, run.value.running) && !working.value)

function heard(text) {
  lines.value = keepTail(lines.value, text, 200)
  nextTick(() => linesBox.value && (linesBox.value.scrollTop = linesBox.value.scrollHeight))
}

async function readPlan() {
  try {
    plan.value = await devRunPlan(props.index)
    if (!run.value.running) command.value = plan.value.command
  } catch (reason) {
    problem.value = String(reason)
  }
}

async function start(again = false, allow = false) {
  problem.value = ''
  asking.value = null
  working.value = true
  try {
    const go = again ? devRunRestart : devRunStart
    if (!allow) lines.value = []
    const info = await go(props.index, command.value, allow)
    if (info.question) {
      asking.value = { question: info.question, again }
      return
    }
    run.value = info
    await readPlan()
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    working.value = false
  }
}

async function stop() {
  problem.value = ''
  working.value = true
  try {
    await devRunStop(props.index)
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    working.value = false
  }
}

function openBrowser() {
  if (link.value) devOpenLink(link.value).catch((reason) => (problem.value = String(reason)))
}

watch(
  () => props.shown,
  (shown) => {
    // the project's files may have changed while it was hidden
    if (shown && !run.value.running) readPlan()
  },
)
onMounted(async () => {
  stops.push(await onDevRunOutput(props.index)(heard))
  stops.push(
    await onDevRunExit(props.index)((code) => {
      run.value = { ...run.value, running: false }
      heard(`\n${endedLine(code)}\n`)
    }),
  )
  try {
    const info = await devRunInfo(props.index)
    run.value = info
    lines.value = keepTail([], info.tail, 200)
    if (info.running) command.value = info.command
  } catch {
    // nothing ran yet
  }
  await readPlan()
})
onBeforeUnmount(() => stops.forEach((stopListening) => stopListening()))
</script>

<template>
  <aside class="run-panel" aria-label="Run">
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>

    <template v-if="phone">
      <p class="phone">{{ phone }}</p>
      <button type="button" class="open-phone" @click="emit('phone')">Open Phone</button>
    </template>

    <template v-else>
      <label class="box">
        <span class="label">Command</span>
        <input
          v-model="command"
          type="text"
          spellcheck="false"
          autocomplete="off"
          :disabled="run.running"
          placeholder="npm run dev"
          aria-describedby="run-source"
          @keydown.enter.prevent="ready && start()"
        />
      </label>
      <p id="run-source" class="source">{{ source }}</p>

      <div v-if="asking" class="ask" role="alertdialog" aria-labelledby="run-ask">
        <p id="run-ask">{{ asking.question }}</p>
        <p class="why">A project's files can run anything on this computer. Castle asks once per project.</p>
        <div class="ask-buttons">
          <button type="button" @click="asking = null">Not now</button>
          <button type="button" class="go" @click="start(asking.again, true)">Run it</button>
        </div>
      </div>

      <div class="runs">
        <button type="button" class="go" :disabled="!ready" @click="start()">&#9654; Run</button>
        <button type="button" :disabled="!run.running || working" title="Stop what this panel started, then run the command again" @click="start(true)">&#8635; Restart</button>
        <button type="button" :disabled="!run.running || working" title="Stops only what this panel started" @click="stop">&#9632; Stop</button>
      </div>

      <button v-if="link" type="button" class="open" :title="link" @click="openBrowser">Open in browser &#8599; <span class="dim">{{ link.replace('http://', '') }}</span></button>

      <p class="state"><span class="dot" :class="{ on: run.running }"></span>{{ run.running ? `Running: ${run.command}` : 'Not running' }}</p>
      <pre v-if="lines.length" ref="linesBox" class="lines">{{ lines.join(String.fromCharCode(10)) }}</pre>
    </template>
  </aside>
</template>

<style scoped>
.run-panel {
  display: flex;
  flex: none;
  flex-direction: column;
  gap: 10px;
  width: 420px;
  max-width: 45%;
  min-height: 0;
  padding: 12px 14px;
  overflow-y: auto;
  border-left: 1px solid var(--line);
  font-size: 13px;
}

.problem {
  margin: 0;
  color: var(--warn, #ffb3b3);
  overflow-wrap: anywhere;
}

.phone {
  margin: 0;
  color: var(--text-dim);
  line-height: 1.5;
}

.open-phone {
  align-self: flex-start;
}

.box {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.label {
  font-size: 11px;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--text-dim);
}

input {
  padding: 7px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.25);
  color: var(--text);
  font-family: Consolas, 'Cascadia Mono', Menlo, monospace;
  font-size: 12.5px;
}

input:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}

input:disabled {
  opacity: 0.7;
}

.source {
  margin: -4px 0 0;
  font-size: 12px;
  color: var(--text-dim);
}

.ask {
  padding: 10px 12px;
  border: 1px solid var(--accent);
  border-radius: 10px;
  background: var(--hover);
}

.ask p {
  margin: 0 0 6px;
  overflow-wrap: anywhere;
}

.ask .why {
  font-size: 12px;
  color: var(--text-dim);
}

.ask-buttons {
  display: flex;
  justify-content: flex-end;
  gap: 6px;
}

.runs {
  display: flex;
  gap: 6px;
}

button {
  padding: 6px 12px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: none;
  color: var(--text);
  font: inherit;
  font-size: 12.5px;
  white-space: nowrap;
  cursor: pointer;
}

.runs button {
  flex: 1;
}

button.go {
  border-color: var(--accent);
  background: var(--accent);
  color: #07142e;
  font-weight: 600;
}

button:disabled {
  opacity: 0.4;
  cursor: default;
}

button:hover:not(:disabled) {
  filter: brightness(1.12);
}

button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.open {
  align-self: flex-start;
  border-color: color-mix(in srgb, var(--good, #8fe3b0) 45%, transparent);
  background: color-mix(in srgb, var(--good, #8fe3b0) 8%, transparent);
}

.dim {
  color: var(--text-dim);
}

.state {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0;
  overflow: hidden;
  color: var(--text-dim);
  white-space: nowrap;
  text-overflow: ellipsis;
}

.dot {
  flex: none;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--text-dim);
  opacity: 0.5;
}

.dot.on {
  background: var(--good, #5fd38a);
  opacity: 1;
}

.lines {
  flex: 1;
  min-height: 120px;
  margin: 0;
  padding: 8px 10px;
  overflow: auto;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: rgba(0, 0, 0, 0.35);
  color: var(--text-dim);
  font-family: Consolas, 'Cascadia Mono', Menlo, monospace;
  font-size: 11.5px;
  white-space: pre-wrap;
  word-break: break-word;
}
</style>
