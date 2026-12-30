<script setup>
// The round arrow back to the newest line, for Chat and Log alike. The parent shows it only while
// the member has scrolled up, inside a `position: relative` box. `unseen` adds a dot: something new
// arrived meanwhile.
defineProps({
  unseen: { type: Boolean, default: false },
})
const emit = defineEmits(['go'])
</script>

<template>
  <button
    type="button"
    class="to-latest"
    :class="{ unseen }"
    :aria-label="unseen ? 'New lines: go to the latest' : 'Go to the latest'"
    :title="unseen ? 'New lines: go to the latest' : 'Go to the latest'"
    @click="emit('go')"
  >
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v13M6 12l6 6 6-6" /></svg>
  </button>
</template>

<style scoped>
.to-latest {
  position: absolute;
  right: 14px;
  bottom: 12px;
  z-index: 3;
  display: grid;
  place-items: center;
  width: 40px;
  height: 40px;
  padding: 0;
  border: 1px solid var(--line);
  border-radius: 50%;
  background: var(--panel-background);
  color: var(--text);
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.4);
  backdrop-filter: blur(8px);
  cursor: pointer;
  animation: rise 160ms ease-out;
}

.to-latest svg {
  width: 20px;
  height: 20px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2.2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.to-latest:hover {
  border-color: var(--accent);
  color: var(--accent);
}

.to-latest:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.to-latest.unseen::after {
  content: '';
  position: absolute;
  top: 2px;
  right: 2px;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: var(--accent);
  box-shadow: 0 0 0 2px var(--panel-background);
}

@keyframes rise {
  from {
    opacity: 0;
    transform: translateY(6px);
  }
}

@media (prefers-reduced-motion: reduce) {
  .to-latest {
    animation: none;
  }
}
</style>
