<script setup>
// What the main window shows where a room was, while the room is in a window of its own.
defineProps({
  // the room's name as its tab says it
  name: { type: String, required: true },
  busy: { type: Boolean, default: false },
})
defineEmits(['back', 'show'])
</script>

<template>
  <section class="room-out" :aria-label="`${name} is in its own window`">
    <div class="card">
      <h2>{{ name }} is in its own window.</h2>
      <p>Everything in it keeps running there.</p>
      <div class="row">
        <button class="primary" :disabled="busy" @click="$emit('back')">Bring {{ name }} back</button>
        <button :disabled="busy" @click="$emit('show')">Show its window</button>
      </div>
    </div>
  </section>
</template>

<style scoped>
.room-out {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  padding: 24px;
}
.card {
  max-width: 460px;
  padding: 28px 32px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background: var(--widget-background);
  backdrop-filter: blur(var(--glass-blur));
  text-align: center;
}
h2 {
  margin: 0 0 8px;
  font-size: 18px;
  font-weight: 600;
}
p {
  margin: 0 0 20px;
  color: var(--text-dim);
}
.row {
  display: flex;
  gap: 10px;
  justify-content: center;
  flex-wrap: wrap;
}
button {
  padding: 8px 16px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
button:hover:not(:disabled) {
  background: var(--hover);
}
button.primary {
  border-color: var(--accent);
  color: var(--accent);
}
button:disabled {
  opacity: 0.5;
  cursor: default;
}
button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
</style>
