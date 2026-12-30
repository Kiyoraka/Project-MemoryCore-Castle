<script setup>
// Where the song is: a thin line in the theme's own shape (seekshapes.js), the played part lit, with the theme's mark
// where the song is. The browser's own slider lies unseen over the picture, so the mouse, the arrow keys and a screen
// reader work the same in every theme; the picture only follows it.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { clock } from '../../views/music/musicActions.js'
import { player, seek } from './musicPlayer.js'
import { HIGH, MARKS, PAD, heightAt, lineOf, partOf, placeOf, trimOf } from './seekshapes.js'

const props = defineProps({
  shape: { type: String, default: 'line' },
})

const ARROW_S = 5

const root = ref(null)
const width = ref(0)
// the second under the hand while it drags: the sound goes there when the hand lets go
const held = ref(null)

const shown = computed(() => held.value ?? player.time)
const x = computed(() => placeOf(partOf(shown.value, player.duration), width.value))
const line = computed(() => lineOf(props.shape, width.value))
const trim = computed(() => trimOf(props.shape, width.value))
const mark = computed(() => `translate(${x.value.toFixed(1)} ${heightAt(props.shape, x.value, width.value).toFixed(1)})`)
const lit = computed(() => ({ clipPath: `inset(0 ${Math.max(0, width.value - x.value).toFixed(1)}px 0 0)` }))

function letGo(event) {
  held.value = null
  seek(Number(event.target.value))
}
function step(seconds) {
  held.value = null
  seek(player.time + seconds)
}
// another song began under the hand: that second belonged to the one before
watch(() => player.take?.path, () => (held.value = null))

let sizes
onMounted(() => {
  sizes = new ResizeObserver(() => (width.value = root.value?.clientWidth ?? 0))
  sizes.observe(root.value)
})
onBeforeUnmount(() => sizes?.disconnect())
</script>

<template>
  <div ref="root" class="song-slider" :class="{ moving: player.playing }" :style="{ '--high': `${HIGH}px`, '--thumb': `${PAD * 2}px` }">
    <template v-if="width">
      <svg class="rest" :width="width" :height="HIGH" aria-hidden="true">
        <path class="line" :d="line" /><path class="line" :d="trim.stroke" /><path class="trim" :d="trim.fill" />
      </svg>
      <svg v-if="player.duration" class="lit" :width="width" :height="HIGH" :style="lit" aria-hidden="true">
        <path class="line" :d="line" /><path class="line" :d="trim.stroke" /><path class="trim" :d="trim.fill" />
      </svg>
      <svg v-if="player.duration" class="mark" :width="width" :height="HIGH" aria-hidden="true">
        <g :transform="mark"><circle class="glow" r="9" /><path :d="MARKS[shape]" /></g>
      </svg>
    </template>
    <input
      type="range"
      min="0"
      :max="player.duration || 1"
      step="any"
      :value="shown"
      :disabled="!player.duration"
      aria-label="Where the song is"
      :aria-valuetext="`${clock(shown)} of ${clock(player.duration)}`"
      @input="held = Number($event.target.value)"
      @change="letGo"
      @pointercancel="held = null"
      @keydown.left.prevent="step(-ARROW_S)"
      @keydown.down.prevent="step(-ARROW_S)"
      @keydown.right.prevent="step(ARROW_S)"
      @keydown.up.prevent="step(ARROW_S)"
    />
  </div>
</template>

<style scoped>
.song-slider {
  position: relative;
  height: var(--high);
  min-width: 0;
}

svg {
  position: absolute;
  top: 0;
  left: 0;
  overflow: visible;
  pointer-events: none;
}

.line {
  fill: none;
  stroke: var(--text-dim);
  stroke-width: 1.4;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.trim {
  fill: var(--text-dim);
}

.rest {
  opacity: 0.55;
}

.lit .line {
  stroke: var(--accent);
  stroke-width: 2;
}

.lit .trim {
  fill: var(--accent);
}

.mark path {
  fill: color-mix(in srgb, var(--accent) 80%, var(--text));
}

.mark .glow {
  fill: var(--accent);
  opacity: 0.3;
}

.moving .glow {
  animation: song-mark 2.4s ease-in-out infinite;
}

@keyframes song-mark {
  50% {
    opacity: 0.55;
  }
}

/* the picture stands still for a member who asks for less motion, and while HOME is hidden */
@media (prefers-reduced-motion: reduce) {
  .moving .glow {
    animation: none;
  }
}

input {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  margin: 0;
  -webkit-appearance: none;
  appearance: none;
  opacity: 0;
  cursor: pointer;
}

input:disabled {
  cursor: default;
}

/* as wide as the free room at the line's ends, so the unseen thumb and the mark stand on the same place */
input::-webkit-slider-thumb {
  -webkit-appearance: none;
  width: var(--thumb);
  height: var(--high);
}

/* the slider is unseen, so its focus is shown around the line */
.song-slider:has(input:focus-visible) {
  border-radius: 6px;
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}
</style>
