<script setup>
// One meter in the theme's look (gaugelook.js): a speedometer dial with its needle and redline, or an
// energy ring that glows as it fills. The ring look stays in GaugeWidget's own markup.
import { computed } from 'vue'
import { REDLINE, arcPath, needleAngle, ticks } from './gaugelook.js'

const props = defineProps({
  value: { type: Number, default: 0 },
  label: { type: String, default: '' },
  look: { type: String, default: 'speedometer' },
  hot: { type: Boolean, default: false },
  kind: { type: String, default: '' }, // cpu, memory, gpu or disk: a colour of its own
})

const C = 40
const R = 32
const track = arcPath(C, C, R, 0, 100)
const redline = arcPath(C, C, R, REDLINE, 100)
const marks = ticks(C, C, R - 4, 10)
const fill = computed(() => (props.value > 0 ? arcPath(C, C, R, 0, Math.min(100, props.value)) : ''))
const needle = computed(() => ({ transform: `rotate(${needleAngle(props.value)}deg)`, transformOrigin: `${C}px ${C}px` }))
const RING = 2 * Math.PI * 30
const ringDash = computed(() => `${(Math.max(0, Math.min(100, props.value)) / 100) * RING} ${RING}`)
</script>

<template>
  <div class="dial" :class="[look, kind, { hot }]" role="meter" :aria-label="label" :aria-valuenow="value" aria-valuemin="0" aria-valuemax="100">
    <svg v-if="look === 'speedometer' || look === 'digital'" viewBox="0 0 80 80" aria-hidden="true">
      <path :d="track" class="track" />
      <path :d="redline" class="redline" />
      <path v-if="fill" :d="fill" class="fill" />
      <line v-for="(t, i) in marks" :key="i" :x1="t.x1" :y1="t.y1" :x2="t.x2" :y2="t.y2" class="tick" :class="{ major: t.major }" />
      <g :style="needle" class="needle">
        <line :x1="C" :y1="C + 6" :x2="C" :y2="C - R + 8" />
      </g>
      <circle :cx="C" :cy="C" r="3.5" class="hub" />
    </svg>
    <svg v-else viewBox="0 0 80 80" aria-hidden="true" class="energy-ring">
      <circle cx="40" cy="40" r="30" class="track" />
      <circle cx="40" cy="40" r="30" class="fill" :stroke-dasharray="ringDash" />
    </svg>
    <span class="value">{{ value }}<small>%</small></span>
    <span class="label">{{ label }}</span>
  </div>
</template>

<style scoped>
.dial {
  position: relative;
  width: 84px;
  height: 84px;
}
svg {
  width: 100%;
  height: 100%;
  overflow: visible;
}
path,
circle,
line {
  fill: none;
}
.track {
  stroke: var(--line);
  stroke-width: 5;
  opacity: 0.5;
}
.redline {
  stroke: var(--gauge-redline, #e2382f);
  stroke-width: 5;
  opacity: 0.85;
}
.fill {
  stroke: var(--accent);
  stroke-width: 5;
  stroke-linecap: round;
  transition: d 0.6s ease, stroke-dasharray 0.6s ease;
}
.memory .fill {
  stroke: var(--accent-2, #8cc8ff);
}
.disk .fill {
  stroke: var(--accent-3, #b9a2ff);
}
.hot .fill {
  stroke: var(--warn, #ffb37a);
}
.tick {
  stroke: var(--text-dim);
  stroke-width: 1;
}
.tick.major {
  stroke: var(--text);
  stroke-width: 1.6;
}
.needle {
  transition: transform 0.6s cubic-bezier(0.3, 1.4, 0.5, 1);
}
.needle line {
  stroke: var(--gauge-needle, #ffffff);
  stroke-width: 2.2;
  stroke-linecap: round;
}
.hub {
  fill: var(--gauge-needle, #ffffff);
}
.energy-ring {
  transform: rotate(-90deg);
}
.energy .track {
  stroke-width: 6;
}
.energy .fill {
  stroke-width: 6;
  filter: drop-shadow(0 0 4px var(--accent)) drop-shadow(0 0 9px var(--accent));
}
.value,
.label {
  position: absolute;
  left: 0;
  right: 0;
  text-align: center;
}
.value {
  top: 46px;
  font-size: 14px;
  font-weight: 600;
}
.energy .value {
  top: 27px;
  font-size: 17px;
}
.value small {
  font-size: 9px;
  opacity: 0.7;
}
.label {
  top: 62px;
  font-size: 10px;
  letter-spacing: 0.12em;
  color: var(--text-dim);
}
.energy .label {
  top: 49px;
}
</style>
