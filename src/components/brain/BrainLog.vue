<script setup>
// LOG while a dream brain answers: that brain's own day, read again every few seconds.
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { brainHouses } from '../../api/castle.js'
import { isTrouble, logWords } from './brain.js'

const props = defineProps({ card: { type: Object, required: true } })
const rows = ref([])
let timer
async function read() {
  try {
    // the newest first; a house is known by its brain's kind and model
    const mine = (await brainHouses()).filter((h) => h.brain.kind === props.card.kind && (props.card.kind === 'codex' || props.card.kind === 'claude' || h.brain.model === props.card.model))
    rows.value = mine.flatMap((h) => h.log).reverse()
  } catch {
    // the last rows stay
  }
}
onMounted(() => {
  read()
  timer = setInterval(read, 5000)
})
onBeforeUnmount(() => clearInterval(timer))
const clock = (at) => new Date(at).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })
</script>

<template>
  <div class="log">
    <h2>{{ card.label }} · today</h2>
    <p v-if="!rows.length">Nothing today yet.</p>
    <p v-for="(r, i) in rows" :key="rows.length - i" :class="{ trouble: isTrouble(r) }"><time>{{ clock(r.at) }}</time> {{ logWords(r) }}</p>
  </div>
</template>

<style scoped>
.log { flex: 1; min-height: 0; padding-right: 10px; overflow-y: auto; scrollbar-width: var(--scrollbar-width); scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track); }
h2 { margin: 0 0 10px; font-size: 13px; font-weight: 600; }
p { margin: 0 0 5px; font-size: 13px; line-height: 1.5; overflow-wrap: anywhere; }
time { margin-right: 6px; color: var(--text-dim); font-size: 12px; }
.trouble { color: var(--warn); }
</style>
