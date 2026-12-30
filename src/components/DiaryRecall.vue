<script setup>
// DIARY > Find a memory: the days a memory's words (and, when it is on, its meaning) found, best
// first, each with the piece that found it. A click opens the day in the reader beside it.
import { recallBy, recallDay, recallPiece } from './diaryrecall.js'

defineProps({
  found: { type: Array, default: () => [] }, // recall.rs Found
  how: { type: String, default: '' },
  current: { type: String, default: '' }, // the open page's file
  busy: { type: Boolean, default: false },
  asked: { type: Boolean, default: false },
})
const emit = defineEmits(['open'])
</script>

<template>
  <div class="diary-recall" aria-live="polite">
    <p v-if="busy" class="note">Looking through your diary…</p>
    <template v-else-if="asked">
      <p v-if="!found.length" class="note">Nothing found. Try other words, or say what happened, where, or how it felt.</p>
      <button v-for="f in found" :key="f.file" :class="{ active: current === f.file }" @click="emit('open', f)">
        <span class="day">{{ recallDay(f.date) }}</span>
        <span class="title">{{ f.title }}</span>
        <span class="snippet">{{ recallPiece(f.snippet) }}</span>
        <span class="by">{{ recallBy(f.by) }}</span>
      </button>
      <p v-if="how" class="how">Found {{ how }}.</p>
    </template>
    <p v-else class="note">Say a memory in your own words and press Enter. It finds the day even when the words differ.</p>
  </div>
</template>

<style scoped>
.diary-recall {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.diary-recall button {
  display: grid;
  gap: 2px;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: none;
  color: var(--text);
  font: inherit;
  font-size: 14px;
  text-align: left;
  cursor: pointer;
}
.diary-recall button:hover {
  background: var(--hover);
}
.diary-recall button.active {
  border-color: var(--accent);
  background: var(--hover);
}
.day {
  font-size: 11px;
  opacity: 0.7;
}
.title {
  font-weight: 600;
}
.snippet {
  font-size: 12px;
  opacity: 0.8;
  overflow: hidden;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}
.by {
  font-size: 11px;
  opacity: 0.6;
}
.note,
.how {
  margin: 4px 0;
  font-size: 12px;
  opacity: 0.75;
}
</style>
