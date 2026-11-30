<script setup>
// The popup before a room comes off (or comes back): every room and pack that goes with it, those
// that keep working with less, the downloads deleted, and what stays. Nothing happens until the
// member presses the button; Esc, Cancel and a click outside leave everything as it was.
import { onBeforeUnmount, onMounted, ref } from 'vue'

const props = defineProps({
  // { title, goes, uses, downloads, stays, button } from roomslibrary.js removalWords / additionWords
  words: { type: Object, required: true },
  busy: { type: Boolean, default: false },
  problem: { type: String, default: '' },
})
const emit = defineEmits(['confirm', 'cancel'])
const win = ref(null)
let before = null

function onKey(event) {
  if (event.key === 'Escape') {
    event.preventDefault()
    event.stopImmediatePropagation()
    if (!props.busy) emit('cancel')
  }
}
onMounted(() => {
  before = document.activeElement
  window.addEventListener('keydown', onKey, true)
  requestAnimationFrame(() => win.value?.querySelector('.rr-cancel')?.focus())
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey, true)
  before?.focus?.({ preventScroll: true })
})
</script>

<template>
  <Teleport to="body">
    <div class="rr-backdrop" role="dialog" aria-modal="true" :aria-label="words.title" @click.self="!busy && emit('cancel')">
      <article ref="win" class="rr-window">
        <h3 class="rr-title">{{ words.title }}</h3>
        <section v-if="words.goes.length" class="rr-group">
          <h4>{{ words.goesTitle }}</h4>
          <p v-for="line in words.goes" :key="line">{{ line }}</p>
        </section>
        <section v-if="words.uses.length" class="rr-group">
          <h4>Keeps working, with less</h4>
          <p v-for="line in words.uses" :key="line">{{ line }}</p>
        </section>
        <section v-if="words.downloads.length" class="rr-group">
          <h4>Downloads deleted</h4>
          <p v-for="line in words.downloads" :key="line">{{ line }}</p>
        </section>
        <section v-if="words.stays" class="rr-group">
          <h4>Stays</h4>
          <p>{{ words.stays }}</p>
        </section>
        <p v-if="problem" class="rr-problem" role="alert">{{ problem }}</p>
        <div class="rr-buttons">
          <button class="rr-cancel" :disabled="busy" @click="emit('cancel')">Cancel</button>
          <button class="rr-go" :disabled="busy" @click="emit('confirm')">{{ busy ? 'Working…' : words.button }}</button>
        </div>
      </article>
    </div>
  </Teleport>
</template>

<style scoped>
.rr-backdrop {
  position: fixed;
  inset: 0;
  z-index: 110;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(6, 4, 20, 0.42);
  -webkit-backdrop-filter: blur(3px);
  backdrop-filter: blur(3px);
}
.rr-window {
  width: min(520px, 90vw);
  max-height: 80vh;
  overflow: auto;
  padding: 20px 22px 18px;
  border: 1px solid var(--line, rgba(200, 180, 255, 0.38));
  border-radius: 16px;
  background: var(--panel-background, rgba(20, 16, 58, 0.62));
  -webkit-backdrop-filter: blur(var(--glass-blur, 12px)) saturate(1.1);
  backdrop-filter: blur(var(--glass-blur, 12px)) saturate(1.1);
  color: var(--text, #f3efff);
  box-shadow: 0 28px 80px rgba(0, 0, 0, 0.5);
  text-align: left;
}
.rr-title {
  margin: 0 0 12px;
  font-size: 16px;
  font-weight: 650;
}
.rr-group {
  margin: 0 0 12px;
}
.rr-group h4 {
  margin: 0 0 4px;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--accent, #b48cff);
}
.rr-group p {
  margin: 2px 0;
  font-size: 13px;
  line-height: 1.45;
  opacity: 0.92;
}
.rr-problem {
  margin: 8px 0;
  font-size: 13px;
  color: #ffb4b4;
}
.rr-buttons {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  margin-top: 16px;
}
.rr-buttons button {
  padding: 8px 16px;
  border-radius: 10px;
  border: 1px solid var(--line, rgba(200, 180, 255, 0.38));
  background: rgba(255, 255, 255, 0.06);
  color: inherit;
  font: inherit;
  font-size: 13px;
  cursor: pointer;
}
.rr-buttons .rr-go {
  border-color: rgba(255, 140, 160, 0.55);
  background: rgba(255, 110, 140, 0.18);
  font-weight: 600;
}
.rr-buttons button:disabled {
  opacity: 0.5;
  cursor: default;
}
</style>
