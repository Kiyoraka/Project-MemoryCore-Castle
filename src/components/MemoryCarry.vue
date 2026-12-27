<script setup>
// Settings > Database > What your companion carries (S-1130-5, Part D): every memory file and session
// section with its weight - an estimate in tokens - and the total that wakes with the companion.
import { computed, inject, onMounted, ref } from 'vue'
import SettingChoice from './settings/SettingChoice.vue'
import SettingRow from './settings/SettingRow.vue'
import SettingText from './settings/SettingText.vue'
import { valueOf } from './settings/settingsDefaults.js'
import { SETTINGS_PAGE } from '../views/settings/settingsPage.js'
import { dreamAccept, dreamChanges, dreamNow, dreamUndo, memorySectionCap, memorySectionWake, memoryWeights } from '../api/castle.js'
import { WAKE_NOTES_FIRST, WAKE_NOTES_RANGE, carried, dreamLine, inOrder, noteChoice, noRoom, suggestedCap, tokenWords, wakeNotesNumber } from './memorycarry.js'

const { settings, saveRow, rows, locked } = inject(SETTINGS_PAGE)

const weights = ref(null)
const problem = ref('')

// one at a time, so the answer on show is always the newest
const queue = inOrder()
function show(work) {
  return queue(async () => {
    try {
      weights.value = carried(await work())
    } catch (reason) {
      problem.value = String(reason)
    }
  })
}
function read() {
  problem.value = ''
  return show(memoryWeights)
}
// a note's choice shows at once; when its answer is in, the weights say what is true
const chosen = ref({})
const CHOICES = [{ value: 'auto', label: 'Automatic' }, { value: 'always', label: 'Always wakes' }, { value: 'sleep', label: 'Sleeps' }]
async function wake(w, choice) {
  problem.value = ''
  chosen.value[w.name] = choice
  await show(() => memorySectionWake(w.name, choice))
  if (chosen.value[w.name] === choice) delete chosen.value[w.name]
}
function cap(w, value) {
  problem.value = ''
  return show(() => memorySectionCap(w.name, value))
}

const wakeTokens = computed(() => valueOf(settings.value, 'wakeNoteTokens'))
const WAKE_WITH = [{ value: 'all', label: 'Everything' }, { value: 'newest', label: 'The newest notes, up to' }]
// a new key puts the saved number back in the box after every try
const tries = ref(0)
async function saveWake(tokens) {
  if (await saveRow('wake-notes', { wakeNoteTokens: tokens })) await read()
  tries.value++
}
function typed(text) {
  const tokens = wakeNotesNumber(text)
  if (tokens !== null) return saveWake(tokens)
  rows.failed('wake-notes', WAKE_NOTES_RANGE)
  tries.value++
}
// Dreams: proposals the member accepts or undoes; the companion never decides
const dreams = ref([])
const dreaming = ref(false)
const dreamSaid = ref('')
async function readDreams() {
  dreams.value = await dreamChanges().catch(() => [])
}
async function dream() {
  dreaming.value = true
  dreamSaid.value = ''
  problem.value = ''
  try {
    dreamSaid.value = (await dreamNow()).join(' · ')
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    dreaming.value = false
    await readDreams()
  }
}
async function decide(change, yes) {
  problem.value = ''
  try {
    await (yes ? dreamAccept(change.id) : dreamUndo(change.id))
  } catch (reason) {
    problem.value = String(reason)
  }
  await readDreams()
  await read()
}
onMounted(readDreams)
onMounted(read)
defineExpose({ read })
</script>

<template>
  <div class="memory-carry">
    <p class="hint">What your companion reads at every wake, weighed. A token is about four characters; the figures are a guide for what is growing.</p>
    <p v-if="problem" class="hint" role="status">{{ problem }}</p>
    <template v-if="weights">
      <p class="total"><strong>{{ tokenWords(weights.waking) }}</strong> wake with your companion.</p>
      <h4 v-if="weights.files.length">Memory files</h4>
      <div v-for="w in weights.files" :key="`f-${w.name}`" class="part">
        <span class="name">{{ w.name }}</span>
        <span class="weight">{{ tokenWords(w.tokens) }}<template v-if="!w.wakes"> · not read at wake</template></span>
      </div>
      <h4 v-if="weights.sections.length">Session memory</h4>
      <p v-if="weights.sections.length" class="hint">A section that sleeps stays out of the wake; your companion is told it is there and how to read it when it matters.</p>
      <SettingRow v-if="weights.sections.length" id="wake-notes" label="Wake with" :description="wakeTokens ? 'Notes that do not fit stay asleep; your companion is still told their titles.' : ''">
        <SettingChoice :model-value="wakeTokens ? 'newest' : 'all'" :options="WAKE_WITH" label="Wake with" :disabled="locked" @update:model-value="(v) => saveWake(v === 'all' ? 0 : WAKE_NOTES_FIRST)" />
        <template v-if="wakeTokens">
          <SettingText :key="tries" class="tokens" :model-value="wakeTokens.toLocaleString('en-US')" label="Tokens of the newest notes" :maxlength="9" :disabled="locked" @save="typed" />
          <span class="weight">tokens</span>
        </template>
      </SettingRow>
      <div v-for="w in weights.sections" :key="`s-${w.name}`" class="part note">
        <span class="name">{{ w.name }}</span>
        <span class="weight">{{ tokenWords(w.tokens) }}<template v-if="noRoom(w)"> · asleep, no room</template></span>
        <SettingChoice :model-value="chosen[w.name] ?? noteChoice(w)" :options="CHOICES" :label="`Wake of ${w.name}`" @update:model-value="(choice) => wake(w, choice)" />
        <span class="cap">
          <template v-if="w.cap">cap {{ w.cap.toLocaleString('en-US') }} · <button type="button" class="link" @click="cap(w, null)">no cap</button></template>
          <button v-else type="button" class="link" :title="'A write that would make it heavier than the cap is refused, and its words kept'" @click="cap(w, suggestedCap(w.tokens))">Cap at {{ suggestedCap(w.tokens).toLocaleString('en-US') }}</button>
        </span>
      </div>
    </template>

    <h4>Dreams</h4>
    <p class="hint">A dream reads your companion's recent diary and session memory and proposes tidier words. Nothing changes until you accept it, and Undo puts the old words back.</p>
    <div class="dream-bar">
      <button type="button" :disabled="dreaming" @click="dream">{{ dreaming ? 'Dreaming…' : 'Dream' }}</button>
      <span v-if="dreamSaid" class="hint">{{ dreamSaid }}</span>
    </div>
    <div v-for="c in dreams" :key="c.id" class="dream" :class="c.state">
      <div class="dream-top">
        <strong>{{ c.target }}</strong>
        <span class="hint">{{ dreamLine(c) }}</span>
      </div>
      <p class="hint">{{ c.reason }}</p>
      <div class="sides">
        <pre class="old">{{ c.oldBody }}</pre>
        <pre class="new">{{ c.newBody }}</pre>
      </div>
      <div class="dream-buttons">
        <button v-if="c.state === 'proposed'" type="button" class="primary" @click="decide(c, true)">Accept</button>
        <button v-if="c.state !== 'undone'" type="button" @click="decide(c, false)">{{ c.state === 'proposed' ? 'Set aside' : 'Undo' }}</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.memory-carry {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.hint {
  margin: 0;
  font-size: 13px;
  opacity: 0.8;
}
.total {
  margin: 4px 0;
}
h4 {
  margin: 10px 0 2px;
  font-size: 11px;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  opacity: 0.8;
}
.part {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  padding: 4px 0;
  border-bottom: 1px solid var(--line, rgba(200, 180, 255, 0.15));
  font-size: 13px;
}
.memory-carry :deep(.setting-row) {
  padding: 8px 0;
}
.tokens :deep(input) {
  width: 90px;
}
/* a long title takes the line to itself; the rest wraps under it */
.note {
  flex-wrap: wrap;
  align-items: center;
  row-gap: 4px;
}
.note .name {
  flex: 1 1 220px;
  min-width: 0;
  overflow-wrap: anywhere;
}
.weight,
.cap {
  opacity: 0.75;
  white-space: nowrap;
  font-size: 12px;
}
.dream-bar {
  display: flex;
  align-items: center;
  gap: 10px;
}
.dream {
  padding: 10px 12px;
  border: 1px solid var(--line, rgba(200, 180, 255, 0.25));
  border-radius: 10px;
}
.dream.undone {
  opacity: 0.6;
}
.dream-top {
  display: flex;
  justify-content: space-between;
  gap: 10px;
}
.sides {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
  margin: 6px 0;
}
.sides pre {
  margin: 0;
  padding: 6px 8px;
  max-height: 180px;
  overflow: auto;
  white-space: pre-wrap;
  font-size: 12px;
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.18);
}
.sides .old {
  opacity: 0.7;
}
.dream-buttons {
  display: flex;
  gap: 8px;
}
.link {
  padding: 0;
  border: 0;
  background: none;
  color: var(--accent, #b48cff);
  font: inherit;
  cursor: pointer;
}
</style>
