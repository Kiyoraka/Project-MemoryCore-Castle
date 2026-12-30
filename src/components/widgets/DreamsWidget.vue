<script setup>
// HOME's DREAMS card: how many of the companion's changes to its own memory wait for the member's answer,
// the sections they are about, and Open. HOME draws it only while the memory lives in its database.
import { onBeforeUnmount, onMounted } from 'vue'
import { waitingWords } from '../dream/dreams.js'
import { useDreams } from '../dream/useDreams.js'

// Widgets are handed the whole data bundle; only declared props are used.
defineOptions({ inheritAttrs: false })

const { waiting, titles, dreaming, readWaiting, openPage } = useDreams()
let timer
onMounted(() => {
  readWaiting()
  timer = setInterval(readWaiting, 60 * 1000)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <section class="widget card dreams" aria-label="Dreams">
    <h3><span class="icon" aria-hidden="true">☾</span>DREAMS</h3>
    <div class="line">
      <span class="count" role="status">{{ dreaming ? 'Dreaming…' : waitingWords(waiting) || 'Reading…' }}</span>
      <button type="button" @click="openPage('home')">Open</button>
    </div>
    <p v-if="titles.length" class="about" :title="titles.join(', ')">{{ titles.join(', ') }}</p>
  </section>
</template>

<style scoped>
.card {
  box-sizing: border-box;
  padding: 12px 18px;
}
h3 {
  margin: 0 0 6px;
  padding-bottom: 6px;
  border-bottom: 1px solid var(--line);
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0.14em;
}
.icon {
  margin-right: 10px;
  color: var(--accent);
}
.line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 6px 10px;
}
.count {
  font-size: 15px;
}
.about {
  margin: 6px 0 0;
  overflow: hidden;
  color: var(--text-dim);
  font-size: 13px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
button {
  padding: 5px 12px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--hover);
  color: var(--text);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
}
button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
</style>
