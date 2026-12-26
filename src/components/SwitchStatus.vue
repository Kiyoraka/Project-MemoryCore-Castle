<script setup>
// A change of who the companion thinks with, while it is under way: what it waits for, Switch now and Cancel.
// Shown in HOME under the name and in Settings beside the choice, so a click there is always answered.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { providerSwitchCancel, providerSwitchNow, providerSwitchStatus } from '../api/castle.js'

// in Settings the outcome is said by the row itself, so only a change still under way is shown
const props = defineProps({ pendingOnly: { type: Boolean, default: false } })
const now = ref({})
const problem = ref('')
const pending = computed(() => !!now.value.target || now.value.phase === 'switching')
const shown = computed(() => (now.value.message && (pending.value || !props.pendingOnly) ? now.value.message : ''))
let timer
async function read() {
  try {
    now.value = (await providerSwitchStatus()) ?? {}
  } catch {
    // outside Castle's window
  }
}
async function press(work) {
  problem.value = ''
  try {
    await work()
    await read()
  } catch (reason) {
    problem.value = String(reason)
  }
}
onMounted(() => {
  read()
  timer = setInterval(read, 1000)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <div v-if="shown || problem" class="switch-status">
    <p v-if="shown" role="status">{{ shown }}</p>
    <template v-if="now.target && now.phase === 'queued'">
      <button title="The reply being written now, if there is one, is cut off." @click="press(providerSwitchNow)">Switch now</button>
      <button @click="press(providerSwitchCancel)">Cancel switch</button>
    </template>
    <p v-if="problem" role="alert">{{ problem }}</p>
  </div>
</template>

<style scoped>
.switch-status { display: flex; flex-wrap: wrap; gap: 6px 8px; align-items: center; }
p { flex-basis: 100%; margin: 0; color: var(--text-dim); font-size: 12.5px; }
button { padding: 4px 10px; border: 1px solid var(--line); border-radius: 8px; background: none; color: var(--text); font: inherit; font-size: 12.5px; cursor: pointer; }
button:hover, button:focus-visible { border-color: var(--accent); outline: none; }
</style>
