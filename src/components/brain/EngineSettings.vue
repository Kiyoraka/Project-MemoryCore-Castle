<script setup>
// The chosen model on this computer: how much it remembers at once (the window), at half the memory, and how long a
// reply is. The stops past what this computer holds are dimmed; the engine itself measures them.
import { computed, ref } from 'vue'
import { brainEngineInfo } from '../../api/castle.js'
import { windowLabel, windowStops, WORD_STOPS } from './brain.js'

const props = defineProps({ engine: { type: Object, required: true } }) // the page's own draft of the choice
const emit = defineEmits(['save'])
const info = ref(null)
const busy = ref(false)
const problem = ref('')
const model = computed(() => props.engine.model)
const chosen = computed(() => props.engine.windows[model.value] ?? 16384)
const half = computed(() => props.engine.half.includes(model.value))
const words = computed(() => props.engine.words[model.value] ?? 0)
const stops = computed(() => windowStops(info.value))
const at = computed(() => Math.max(0, stops.value.findIndex((s) => s.size >= chosen.value)))

async function measure() {
  busy.value = true
  problem.value = ''
  try {
    info.value = await brainEngineInfo()
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = false
  }
}
function setWindow(i) {
  const stop = stops.value[i]
  if (!stop) return
  problem.value = stop.fits ? '' : `${stop.label} needs ${stop.gb} GB more than this computer has free now.`
  if (!stop.fits) return
  props.engine.windows[model.value] = stop.size
  emit('save')
}
function setHalf(on) {
  props.engine.half = on ? [...props.engine.half, model.value] : props.engine.half.filter((m) => m !== model.value)
  info.value = null
  emit('save')
}
function setWords(i) {
  if (WORD_STOPS[i]) props.engine.words[model.value] = WORD_STOPS[i]
  else delete props.engine.words[model.value]
  emit('save')
}
</script>

<template>
  <div class="engine">
    <div class="line"><span>Window <b>{{ windowLabel(chosen) }}</b></span><button type="button" :disabled="busy" @click="measure">{{ busy ? 'Loading the model…' : 'Measure this computer' }}</button></div>
    <template v-if="stops.length">
      <input type="range" min="0" :max="stops.length - 1" :value="at" aria-label="Window" @change="setWindow(+$event.target.value); $event.target.value = at" />
      <div class="stops"><span v-for="(s, i) in stops" :key="s.size" :class="{ dim: !s.fits, on: i === at }" :title="`${s.gb} GB`">{{ s.label }}</span></div>
    </template>
    <label class="tick"><input type="checkbox" :checked="half" @change="setHalf($event.target.checked)" /> Half-size memory<small> · a window twice as large in the same room</small></label>
    <span>Reply length <b>{{ words ? `about ${words} words` : 'as it likes' }}</b></span>
    <input type="range" min="0" :max="WORD_STOPS.length - 1" :value="WORD_STOPS.indexOf(words)" aria-label="Reply length" @change="setWords(+$event.target.value)" />
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
  </div>
</template>

<style scoped>
.engine { display: flex; flex-direction: column; gap: 7px; color: var(--text-dim); font-size: 12px; }
.line { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
b { color: var(--text); font-weight: 600; }
input[type='range'] { width: 100%; accent-color: var(--accent); }
.stops { display: flex; justify-content: space-between; font-size: 11px; }
.stops .dim { opacity: 0.4; }
.stops .on { color: var(--accent); }
.tick { display: flex; align-items: baseline; gap: 8px; }
.tick input { accent-color: var(--accent); }
button { padding: 5px 11px; border: 1px solid var(--line); border-radius: 8px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
button:disabled { opacity: 0.5; cursor: default; }
.problem { margin: 0; color: var(--warn); font-size: 12.5px; }
</style>
