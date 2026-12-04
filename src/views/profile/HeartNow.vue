<script setup>
// PROFILE's heart card, above either look: what the companion feels right now, each feeling with
// its strength, its cause and when it fades, then today's eased or faded ones (heart.rs). Settled
// most of the time; hidden when the member keeps the companion without a heart.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { heartNow } from '../../api/castle.js'

const props = defineProps({ companion: { type: String, default: 'Your companion' } })

const heart = ref(null)
let timer
async function read() {
  try { heart.value = await heartNow() } catch { heart.value = null }
}
onMounted(() => { read(); timer = setInterval(read, 60_000) })
onBeforeUnmount(() => clearInterval(timer))

const live = computed(() => heart.value?.live ?? [])
const earlier = computed(() => (heart.value?.today ?? []).filter((f) => !live.value.some((l) => l.id === f.id)))
const fadesAt = (f) => f.fadesAt.slice(11)
</script>

<template>
  <section v-if="heart?.on" class="heart-now" :aria-label="`What ${props.companion} feels right now`">
    <p class="title">&#x2665; Right now</p>
    <p v-if="!live.length" class="settled">{{ props.companion }} is settled - nothing in particular moves it right now.</p>
    <ul v-else class="live">
      <li v-for="f in live" :key="f.id" :class="{ heavy: f.heavy }">
        <span class="word">{{ f.feeling }}</span>
        <span class="strength">{{ f.strength }}</span>
        <span class="cause">{{ f.cause }}</span>
        <span class="when">since {{ f.feltAt }}, fades {{ fadesAt(f) }}</span>
      </li>
    </ul>
    <details v-if="earlier.length" class="earlier">
      <summary>Earlier today ({{ earlier.length }})</summary>
      <ul>
        <li v-for="f in earlier" :key="f.id">
          <span class="word">{{ f.feeling }}</span> {{ f.cause }}
          <span class="when">{{ f.easedAt ? `eased ${f.easedAt}${f.easedWhy ? ' - ' + f.easedWhy : ''}` : 'faded' }}</span>
        </li>
      </ul>
    </details>
  </section>
</template>

<style scoped>
.heart-now {
  border: 1px solid var(--line);
  border-radius: 10px;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.title {
  margin: 0;
  font-size: 12px;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--accent);
}
.settled {
  margin: 0;
  color: var(--text-dim);
  font-size: 13px;
  font-style: italic;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.live li {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 4px 8px;
  font-size: 13px;
}
.word {
  font-weight: 600;
  color: var(--text);
}
.heavy .word { color: var(--warn); }
.strength {
  font-size: 11px;
  color: var(--text-dim);
  border: 1px solid var(--line);
  border-radius: 999px;
  padding: 0 7px;
}
.cause { color: var(--text); }
.when {
  font-size: 11px;
  color: var(--text-dim);
}
.earlier summary {
  cursor: pointer;
  font-size: 12px;
  color: var(--text-dim);
}
.earlier li {
  font-size: 12px;
  color: var(--text-dim);
}
</style>
