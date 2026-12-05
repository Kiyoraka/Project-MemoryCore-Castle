<script setup>
// One big stand-alone meter (theme.json standDials), drawn after his reference (Dec 5 2026, the chosen
// superbike design): a thick polished chrome bezel, a black face, white ticks and numbers, a red redline
// band on the outer edge of the last fifth, a white needle on a chrome hub, the label underneath. CPU
// reads as a speedometer, RAM as a tachometer (x10%), DISK as a fuel gauge with a drive on its face.
// The energy look is a big glowing ring instead.
import { computed } from 'vue'
import { REDLINE, SCALES, arcPath, needleAngle, scaleMarks, ticks } from './gaugelook.js'

const props = defineProps({
  value: { type: Number, default: 0 },
  label: { type: String, default: '' },
  kind: { type: String, default: 'cpu' }, // cpu | memory | disk
  look: { type: String, default: 'speedometer' }, // speedometer | energy | digital
  hot: { type: Boolean, default: false },
})

const C = 100
const FACE = 80
const uid = `bd-${Math.random().toString(36).slice(2, 8)}`
const marks = computed(() => scaleMarks(props.kind, C, C, FACE - 26))
// the digital dash dial (theme gaugeLook digital): each meter its own colour, the value's arc, the 0-100 marks
const digitalMarks = scaleMarks('digital', C, C, 58)
const digitalTicks = ticks(C, C, 80, 20)
const digitalTrack = arcPath(C, C, 74, 0, 100)
const digitalRed = arcPath(C, C, 74, REDLINE, 100)
const digitalFill = computed(() => (props.value > 0 ? arcPath(C, C, 74, 0, Math.min(100, props.value)) : ''))
const minor = ticks(C, C, FACE - 6, 20)
const redline = arcPath(C, C, FACE - 3, REDLINE, 100)
const caption = computed(() => SCALES[props.kind]?.caption ?? '')
const needle = computed(() => ({ transform: `rotate(${needleAngle(props.value)}deg)`, transformOrigin: `${C}px ${C}px` }))
const RING = 2 * Math.PI * 78
const ringDash = computed(() => `${(Math.max(0, Math.min(100, props.value)) / 100) * RING} ${RING}`)
</script>

<template>
  <div class="big-dial" :class="[look, kind, { hot }]" role="meter" :aria-label="label" :aria-valuenow="value" aria-valuemin="0" aria-valuemax="100">
    <svg v-if="look === 'speedometer'" viewBox="0 0 200 200" aria-hidden="true">
      <defs>
        <linearGradient :id="`${uid}-chrome`" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stop-color="#f4f6f8" />
          <stop offset="0.35" stop-color="#8b9096" />
          <stop offset="0.55" stop-color="#e6e9ec" />
          <stop offset="0.8" stop-color="#5c6066" />
          <stop offset="1" stop-color="#c9cdd2" />
        </linearGradient>
        <radialGradient :id="`${uid}-face`" cx="0.5" cy="0.42" r="0.6">
          <stop offset="0" stop-color="#1c1d20" />
          <stop offset="1" stop-color="#050506" />
        </radialGradient>
        <radialGradient :id="`${uid}-hub`" cx="0.35" cy="0.35" r="0.7">
          <stop offset="0" stop-color="#ffffff" />
          <stop offset="1" stop-color="#6a6e74" />
        </radialGradient>
      </defs>
      <circle :cx="C" :cy="C" r="97" :fill="`url(#${uid}-chrome)`" />
      <circle :cx="C" :cy="C" r="89" fill="#2a2c30" />
      <circle :cx="C" :cy="C" r="86" :fill="`url(#${uid}-chrome)`" opacity="0.55" />
      <circle :cx="C" :cy="C" :r="FACE + 2" :fill="`url(#${uid}-face)`" />
      <path :d="redline" class="redline" />
      <line v-for="(t, i) in minor" :key="i" :x1="t.x1" :y1="t.y1" :x2="t.x2" :y2="t.y2" class="tick" :class="{ major: i % 2 === 0 }" />
      <text v-for="m in marks" :key="m.text" :x="m.x" :y="m.y" class="mark" text-anchor="middle" dominant-baseline="central">{{ m.text }}</text>
      <text v-if="caption" :x="C" :y="C + 30" class="caption" text-anchor="middle">{{ caption }}</text>
      <g v-if="kind === 'disk'" class="drive" :transform="`translate(${C - 9} ${C + 26})`">
        <ellipse cx="9" cy="3" rx="9" ry="3" />
        <path d="M0 3 v12 a9 3 0 0 0 18 0 v-12" />
        <path d="M0 9 a9 3 0 0 0 18 0" />
      </g>
      <g :style="needle" class="needle">
        <polygon :points="`${C - 2.6},${C + 14} ${C + 2.6},${C + 14} ${C + 0.8},${C - FACE + 12} ${C - 0.8},${C - FACE + 12}`" />
      </g>
      <circle :cx="C" :cy="C" r="8" :fill="`url(#${uid}-hub)`" />
      <circle :cx="C" :cy="C" r="3" fill="#1a1b1e" />
    </svg>
    <svg v-else-if="look === 'digital'" viewBox="0 0 200 200" aria-hidden="true" class="digital">
      <circle :cx="C" :cy="C" r="97" class="d-bezel" />
      <circle :cx="C" :cy="C" r="90" class="d-face" />
      <path :d="digitalTrack" class="d-track" />
      <path :d="digitalRed" class="d-red" />
      <path v-if="digitalFill" :d="digitalFill" class="d-fill" />
      <line v-for="(t, i) in digitalTicks" :key="i" :x1="t.x1" :y1="t.y1" :x2="t.x2" :y2="t.y2" class="d-tick" :class="{ major: t.major }" />
      <text v-for="m in digitalMarks" :key="m.text" :x="m.x" :y="m.y" class="d-mark" text-anchor="middle" dominant-baseline="central">{{ m.text }}</text>
      <text :x="C" :y="C + 6" class="d-value" text-anchor="middle">{{ value }}</text>
      <text :x="C" :y="C + 30" class="d-unit" text-anchor="middle">%</text>
    </svg>
    <svg v-else viewBox="0 0 200 200" aria-hidden="true" class="energy-ring">
      <circle cx="100" cy="100" r="78" class="track" />
      <circle cx="100" cy="100" r="78" class="fill" :stroke-dasharray="ringDash" />
    </svg>
    <span v-if="look === 'energy'" class="value">{{ value }}<small>%</small></span>
    <span class="label">{{ label }}</span>
  </div>
</template>

<style scoped>
.big-dial {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 176px;
}
svg {
  width: 176px;
  height: 176px;
  filter: drop-shadow(0 6px 14px rgba(0, 0, 0, 0.55));
}
.redline {
  fill: none;
  stroke: var(--gauge-redline, #e2382f);
  stroke-width: 7;
}
.tick {
  stroke: rgba(255, 255, 255, 0.75);
  stroke-width: 1.4;
}
.tick.major {
  stroke: #ffffff;
  stroke-width: 2.6;
}
.mark {
  fill: #ffffff;
  font-size: 15px;
  font-weight: 600;
  font-family: 'Segoe UI', system-ui, sans-serif;
}
.disk .mark {
  font-size: 18px;
}
.caption {
  fill: rgba(255, 255, 255, 0.6);
  font-size: 10px;
  letter-spacing: 0.08em;
}
.drive {
  fill: none;
  stroke: #ffffff;
  stroke-width: 1.6;
}
.needle {
  transition: transform 0.7s cubic-bezier(0.3, 1.4, 0.5, 1);
}
.needle polygon {
  fill: var(--gauge-needle, #ffffff);
  filter: drop-shadow(0 0 3px rgba(255, 255, 255, 0.45));
}
.hot .needle polygon {
  fill: var(--gauge-redline, #e2382f);
}
.d-bezel {
  fill: #18191c;
  stroke: #3a3c41;
  stroke-width: 3;
}
.d-face {
  fill: #050607;
}
.d-track {
  fill: none;
  stroke: rgba(255, 255, 255, 0.1);
  stroke-width: 10;
}
.d-red {
  fill: none;
  stroke: var(--gauge-redline, #e2382f);
  stroke-width: 10;
  opacity: 0.55;
}
.d-fill {
  fill: none;
  stroke: var(--dial-colour);
  stroke-width: 10;
  stroke-linecap: round;
  filter: drop-shadow(0 0 5px var(--dial-colour));
  transition: d 0.6s ease;
}
.cpu {
  --dial-colour: var(--dial-cpu, #2aa8ff);
}
.memory {
  --dial-colour: var(--dial-ram, #ff3b3b);
}
.disk {
  --dial-colour: var(--dial-disk, #22c58b);
}
.d-tick {
  stroke: rgba(255, 255, 255, 0.55);
  stroke-width: 1.2;
}
.d-tick.major {
  stroke: #fff;
  stroke-width: 2.2;
}
.d-mark {
  fill: #e8e8ea;
  font-size: 13px;
  font-family: 'Segoe UI', system-ui, sans-serif;
}
.d-value {
  fill: #fff;
  font-size: 46px;
  font-weight: 700;
  font-family: 'Segoe UI', system-ui, sans-serif;
}
.d-unit {
  fill: #c9c9ce;
  font-size: 16px;
}
.energy-ring {
  transform: rotate(-90deg);
}
.energy .track {
  fill: none;
  stroke: var(--line);
  stroke-width: 12;
  opacity: 0.5;
}
.energy .fill {
  fill: none;
  stroke: var(--accent);
  stroke-width: 12;
  stroke-linecap: round;
  filter: drop-shadow(0 0 6px var(--accent)) drop-shadow(0 0 14px var(--accent));
  transition: stroke-dasharray 0.6s ease;
}
.value {
  position: absolute;
  top: 62px;
  left: 0;
  right: 0;
  text-align: center;
  font-size: 34px;
  font-weight: 700;
  text-shadow: 0 0 10px var(--accent);
}
.value small {
  font-size: 16px;
}
.label {
  margin-top: 6px;
  font-size: 18px;
  letter-spacing: 0.24em;
  color: #ffffff;
  text-shadow: 0 2px 8px rgba(0, 0, 0, 0.85);
}
</style>
