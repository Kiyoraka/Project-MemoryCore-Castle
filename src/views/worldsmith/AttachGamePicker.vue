<script setup>
// WORLDSMITH's Attach game picker (the Keep's S-1128-16 and S-1128-22; his pick attach-game-1): tabs
// Applications / Windows / Processes, a search box, refused games greyed with their reason, a game that
// only talks to the internet with an amber Online pill and the warning above the buttons - Attach
// anyway on the member's yes, remembered per game (You said yes, Forget). Let my companion choose asks
// the room's companion for one PICK; the member presses Attach. Nothing touches a game without that press.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { getSettings, onWorldsmithOutput, saveSettings, worldsmithCall } from '../../api/castle.js'
import { ONLINE_WORDS, applications, attachArgs, everyRow, needsYes, pickLine, readRows, searchRows, withYes } from './picker.js'

const props = defineProps({
  remembered: { type: Array, default: () => [] }, // the games Castle has numbers for (memory.games)
  canProcesses: { type: Boolean, default: false }, // the helper lists every process (caps: processes)
  companion: { type: String, default: 'your companion' },
  ask: { type: Function, default: null }, // types a word into the room's session (writeToSession)
})
const emit = defineEmits(['close', 'attach'])

const tab = ref('applications')
const query = ref('')
const games = ref([])
const processes = ref([])
const chosen = ref(null)
const problem = ref('')
const yeses = ref([])
const suggestion = ref(null) // { pid, why } from the companion
const asking = ref(false)
let stopListening = null
let heard = ''

const TABS = computed(() => [
  { id: 'applications', label: 'Applications' },
  { id: 'windows', label: 'Windows' },
  ...(props.canProcesses ? [{ id: 'processes', label: 'Processes' }] : []),
])
const rows = computed(() => {
  const list = tab.value === 'processes' ? processes.value : tab.value === 'windows' ? everyRow(games.value) : applications(games.value)
  return searchRows(tab.value === 'processes' ? everyRow(list) : list, query.value)
})
const warned = computed(() => chosen.value && needsYes(chosen.value))

async function read() {
  problem.value = ''
  try {
    const s = await getSettings().catch(() => null)
    yeses.value = s?.worldsmithOnlineOk ?? []
    games.value = readRows(await worldsmithCall('games'), 'games', props.remembered, yeses.value)
    if (props.canProcesses) processes.value = readRows(await worldsmithCall('processes').catch(() => ({ processes: [] })), 'processes', props.remembered, yeses.value)
  } catch (e) {
    problem.value = String(e?.message ?? e)
  }
}

function choose(row) {
  if (row.refused) return
  chosen.value = row
}

async function forget(row) {
  yeses.value = withYes(yeses.value, row.exe, false)
  await keepYeses()
  for (const list of [games, processes]) list.value = list.value.map((r) => (r.exe === row.exe ? { ...r, saidYes: false } : r))
  if (chosen.value?.exe === row.exe) chosen.value = { ...chosen.value, saidYes: false }
}

async function keepYeses() {
  const s = await getSettings().catch(() => null)
  if (s) await saveSettings({ ...s, worldsmithOnlineOk: yeses.value }).catch(() => {})
}

async function attach() {
  const row = chosen.value
  const confirmed = !!warned.value
  const args = attachArgs(row, confirmed)
  if (!args) return
  if (confirmed) {
    yeses.value = withYes(yeses.value, row.exe, true)
    await keepYeses()
  }
  emit('attach', row, args)
}

// the companion looks at the list and answers one PICK line in the room's session
async function letCompanionChoose() {
  if (!props.ask || asking.value) return
  asking.value = true
  problem.value = ''
  suggestion.value = null
  heard = ''
  stopListening?.()
  stopListening = await onWorldsmithOutput((data) => {
    heard = (heard + String(data ?? '')).slice(-8000)
    const pick = pickLine(heard)
    if (pick) {
      suggestion.value = pick
      asking.value = false
      const row = [...games.value, ...processes.value].find((r) => r.pid === pick.pid)
      if (row && !row.refused) chosen.value = row
      stopListening?.()
      stopListening = null
    }
  })
  try {
    await props.ask('choose game')
  } catch (reason) {
    // not sent: she is asking something of her own
    problem.value = String(reason?.message ?? reason)
    asking.value = false
    stopListening?.()
    stopListening = null
    return
  }
  setTimeout(() => (asking.value = false), 90000)
}

onMounted(read)
onBeforeUnmount(() => stopListening?.())
</script>

<template>
  <!-- over the whole window, centred: the room's dock (with its blur) would otherwise box it in -->
  <Teleport to="body">
  <div class="ag-backdrop" @click.self="emit('close')">
    <section class="ag" role="dialog" aria-modal="true" aria-label="Attach a game">
      <h3>Attach a game</h3>
      <div class="ag-tabs" role="tablist" aria-label="Which programs">
        <button v-for="t in TABS" :key="t.id" role="tab" :aria-selected="tab === t.id" :class="{ on: tab === t.id }" @click="tab = t.id">{{ t.label }}</button>
      </div>
      <input v-model="query" class="ag-search" type="search" placeholder="Search" aria-label="Search games" />
      <p v-if="problem" class="ag-problem" role="alert">{{ problem }}</p>
      <ul class="ag-list" aria-label="Games">
        <li v-for="r in rows" :key="r.pid">
          <button class="ag-row" :class="{ chosen: chosen?.pid === r.pid, refused: r.refused, suggested: suggestion?.pid === r.pid }" :disabled="r.refused" :title="r.refused ? r.reason : r.exe" @click="choose(r)" @dblclick="!needsYes(r) && (choose(r), attach())">
            <span class="ag-badge">{{ r.title.slice(0, 1).toUpperCase() }}</span>
            <span class="ag-name">{{ r.title }}<small v-if="tab === 'processes' && r.title !== r.exe"> · {{ r.exe }}</small></span>
            <span v-if="r.refused" class="ag-state refused">Refused: {{ r.reason }}</span>
            <template v-else-if="r.warning && r.saidYes">
              <span class="ag-state yes">✓ You said yes</span>
              <span class="ag-forget" role="button" tabindex="0" @click.stop="forget(r)" @keydown.enter.stop="forget(r)">Forget</span>
            </template>
            <span v-else-if="r.warning" class="ag-pill">Online</span>
            <span v-else-if="r.remembered" class="ag-state">Remembered</span>
          </button>
        </li>
        <li v-if="!rows.length" class="ag-empty">No game window is open. Start your game, then <button class="ag-link" @click="read">look again</button>.</li>
      </ul>
      <p v-if="suggestion" class="ag-suggest">{{ suggestion.pid ? `${companion} suggests this one: ${suggestion.why}` : `${companion}: ${suggestion.why}` }}</p>
      <div v-if="warned" class="ag-warn" role="alert">
        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9" /><path d="M3 12h18M12 3c3 3.5 3 14.5 0 18M12 3c-3 3.5-3 14.5 0 18" /></svg>
        <span>{{ ONLINE_WORDS }}</span>
      </div>
      <footer class="ag-foot">
        <button class="ag-companion" :disabled="!ask || asking" @click="letCompanionChoose">✦ {{ asking ? `${companion} is looking…` : 'Let my companion choose' }}</button>
        <span class="ag-spacer"></span>
        <button class="ag-back" @click="emit('close')">{{ warned ? 'Back' : 'Cancel' }}</button>
        <button class="ag-go" :disabled="!chosen" @click="attach">{{ warned ? 'Attach anyway' : 'Attach' }}</button>
      </footer>
    </section>
  </div>
  </Teleport>
</template>

<style scoped>
.ag-backdrop {
  position: fixed;
  inset: 0;
  z-index: 1000;
  --accent: #b7a6ff;
  --line: rgba(183, 166, 255, 0.28);
  --text: #eef0ff;
  --text-dim: #a9afd0;
  display: grid;
  place-items: center;
  background: rgba(2, 4, 14, 0.62);
}
.ag {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: min(760px, 92vw);
  max-height: 88vh;
  padding: 22px 24px;
  border: 1px solid color-mix(in srgb, var(--accent) 55%, transparent);
  border-radius: 16px;
  background: rgba(8, 12, 32, 0.96);
  box-shadow: 0 0 40px rgba(120, 90, 255, 0.25);
}
h3 {
  margin: 0;
  font-size: 24px;
  text-align: center;
}
.ag-tabs {
  display: flex;
  border-bottom: 1px solid var(--line);
}
.ag-tabs button {
  flex: 1;
  padding: 10px;
  border: 0;
  border-bottom: 2px solid transparent;
  background: none;
  color: var(--text-dim);
  font: inherit;
  cursor: pointer;
}
.ag-tabs button.on {
  border-bottom-color: var(--accent);
  color: var(--text);
}
.ag-search {
  padding: 10px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: transparent;
  color: var(--text);
  font: inherit;
}
.ag-problem,
.ag-empty,
.ag-suggest {
  margin: 0;
  color: var(--text-dim);
  font-size: 13px;
}
.ag-suggest {
  color: color-mix(in srgb, var(--accent) 70%, white);
}
.ag-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  list-style: none;
  min-height: 120px;
}
.ag-row {
  display: flex;
  align-items: center;
  gap: 14px;
  width: 100%;
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.02);
  color: var(--text);
  font: inherit;
  text-align: left;
  cursor: pointer;
}
.ag-row.chosen {
  border-color: #f2c14e;
  box-shadow: 0 0 12px rgba(242, 193, 78, 0.3);
}
.ag-row.suggested:not(.chosen) {
  border-color: color-mix(in srgb, var(--accent) 70%, transparent);
}
.ag-row.refused {
  opacity: 0.5;
  cursor: default;
}
.ag-badge {
  display: grid;
  place-items: center;
  flex: none;
  width: 34px;
  height: 34px;
  border-radius: 8px;
  background: color-mix(in srgb, var(--accent) 45%, transparent);
  font-weight: 700;
}
.ag-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.ag-name small {
  color: var(--text-dim);
}
.ag-state {
  color: var(--text-dim);
  font-size: 13px;
}
.ag-state.yes {
  color: #3ddc84;
}
.ag-forget,
.ag-link {
  border: 0;
  background: none;
  color: color-mix(in srgb, var(--accent) 70%, white);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
}
.ag-pill {
  padding: 3px 12px;
  border: 1px solid #c9a227;
  border-radius: 99px;
  background: rgba(242, 193, 78, 0.12);
  color: #f2c14e;
  font-size: 13px;
}
.ag-warn {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 12px 16px;
  border: 1px solid rgba(242, 193, 78, 0.45);
  border-radius: 12px;
  background: rgba(242, 193, 78, 0.08);
  color: #f7d98a;
  font-size: 14px;
}
.ag-warn svg {
  flex: none;
  width: 30px;
  height: 30px;
  fill: none;
  stroke: #f2c14e;
  stroke-width: 1.6;
}
.ag-foot {
  display: flex;
  align-items: center;
  gap: 10px;
}
.ag-spacer {
  flex: 1;
}
.ag-companion,
.ag-back {
  padding: 10px 18px;
  border: 1px solid color-mix(in srgb, var(--accent) 60%, transparent);
  border-radius: 10px;
  background: none;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
.ag-go {
  padding: 10px 22px;
  border: 1px solid #f2c14e;
  border-radius: 10px;
  background: linear-gradient(180deg, #f5cf6a, #d9a53a);
  color: #1d1300;
  font: inherit;
  font-weight: 700;
  cursor: pointer;
}
.ag-go:disabled,
.ag-companion:disabled {
  filter: grayscale(0.6) brightness(0.75);
  cursor: default;
}
</style>
