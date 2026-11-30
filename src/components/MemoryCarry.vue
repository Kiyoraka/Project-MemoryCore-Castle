<script setup>
// Settings > Database > What your companion carries (S-1130-5, Part D): every memory file and session
// section with its weight - an estimate in tokens - and the total that wakes with the companion.
import { onMounted, ref } from 'vue'
import SettingSwitch from './settings/SettingSwitch.vue'
import { memorySectionCap, memorySectionSleep, memoryWeights } from '../api/castle.js'
import { carried, suggestedCap, tokenWords } from './memorycarry.js'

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
.link {
  padding: 0;
  border: 0;
  background: none;
  color: var(--accent, #b48cff);
  font: inherit;
  cursor: pointer;
}
</style>
