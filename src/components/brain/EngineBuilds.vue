<script setup>
// The engine's own download: one build for any graphics card, one for NVIDIA's. Fetched from Castle's own release and
// kept only when it is exactly the file Castle knows.
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { brainEngineInstall, onEngineInstall } from '../../api/castle.js'

const props = defineProps({ state: { type: Object, required: true } })
const emit = defineEmits(['state'])
const WORDS = { vulkan: ['Any graphics card', 'Vulkan'], cuda: ['NVIDIA RTX and GTX 16', 'CUDA, the quicker one there'] }
const going = ref(null) // { build, done, total }
const problem = ref('')
let stop = null
onMounted(async () => { stop = await onEngineInstall((p) => { if (going.value) going.value = p }).catch(() => null) })
onBeforeUnmount(() => stop?.())
const mb = (n) => `${Math.round(n / 1048576).toLocaleString()} MB`

async function get(build) {
  going.value = { build, done: 0, total: 0 }
  problem.value = ''
  try {
    emit('state', await brainEngineInstall(build))
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    going.value = null
  }
}
</script>

<template>
  <div class="builds">
    <div v-for="b in props.state.builds" :key="b.build" class="build">
      <span>{{ WORDS[b.build][0] }}<small> · {{ WORDS[b.build][1] }}</small></span>
      <small v-if="b.here && state.choice.engine.build === b.build">In use</small>
      <small v-else-if="going?.build === b.build">{{ going.total ? `${Math.round((going.done * 100) / going.total)}%` : 'Starting…' }}</small>
      <button v-else type="button" :disabled="!!going || !b.bytes" @click="get(b.build)">{{ !b.bytes ? 'Not released yet' : b.here ? 'Use this' : `Download ${mb(b.bytes)}` }}</button>
    </div>
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
  </div>
</template>

<style scoped>
.builds { display: flex; flex-direction: column; gap: 6px; }
.build { display: flex; align-items: center; justify-content: space-between; gap: 10px; color: var(--text); font-size: 13px; }
small { color: var(--text-dim); font-size: 12px; }
button { padding: 5px 11px; border: 1px solid var(--line); border-radius: 8px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
button:hover:not(:disabled), button:focus-visible { border-color: var(--accent); outline: none; }
button:disabled { opacity: 0.5; cursor: default; }
.problem { margin: 0; color: var(--warn); font-size: 12.5px; }
</style>
