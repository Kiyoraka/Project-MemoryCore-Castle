<script setup>
// Settings > Database > What your companion carries (S-1130-5, Part D): every memory file and session
// section with its weight - an estimate in tokens - and the total that wakes with the companion.
import { onMounted, ref } from 'vue'
import SettingSwitch from './settings/SettingSwitch.vue'
import { dreamAccept, dreamChanges, dreamNow, dreamUndo, memorySectionCap, memorySectionSleep, memoryWeights } from '../api/castle.js'
import { carried, dreamLine, suggestedCap, tokenWords } from './memorycarry.js'

const weights = ref(null)
const problem = ref('')

async function read() {
  problem.value = ''
  try {
    weights.value = carried(await memoryWeights())
  } catch (reason) {
    problem.value = String(reason)
  }
}
async function sleep(w, on) {
  problem.value = ''
  try {
    weights.value = carried(await memorySectionSleep(w.name, on))
  } catch (reason) {
    problem.value = String(reason)
  }
}
async function cap(w, value) {
  problem.value = ''
  try {
    weights.value = carried(await memorySectionCap(w.name, value))
  } catch (reason) {
    problem.value = String(reason)
  }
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
    <template v-else-if="weights">
      <p class="total"><strong>{{ tokenWords(weights.waking) }}</strong> wake with your companion.</p>
      <h4 v-if="weights.files.length">Memory files</h4>
      <div v-for="w in weights.files" :key="`f-${w.name}`" class="part">
        <span class="name">{{ w.name }}</span>
        <span class="weight">{{ tokenWords(w.tokens) }}<template v-if="!w.wakes"> · not read at wake</template></span>
      </div>
      <h4 v-if="weights.sections.length">Session memory</h4>
      <p v-if="weights.sections.length" class="hint">A section that sleeps stays out of the wake; your companion is told it is there and how to read it when it matters.</p>
      <div v-for="w in weights.sections" :key="`s-${w.name}`" class="part">
        <span class="name">{{ w.name }}</span>
        <span class="weight">{{ tokenWords(w.tokens) }}</span>
        <SettingSwitch :model-value="!!w.sleeps" :label="`${w.name} sleeps until asked`" @update:model-value="(on) => sleep(w, on)" />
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
