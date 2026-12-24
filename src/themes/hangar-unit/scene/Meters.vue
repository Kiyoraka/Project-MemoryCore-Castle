<script setup>
// RAM, CPU and DISK as three cockpit rings inside Castle's own GAUGES card.
import { useMeters } from '../../stage/meters.js'
const props = defineProps({ visible: { type: Boolean, default: true } })
const rows = useMeters(() => props.visible)
// 40 plates around three quarters of a circle; the last fifth of them is the orange zone
const N = 40
function plate(i) {
  const a = ((135 + (i * 270) / (N - 1)) * Math.PI) / 180
  const p = (r, d) => `${(100 + r * Math.cos(a + d)).toFixed(1)},${(100 + r * Math.sin(a + d)).toFixed(1)}`
  return `${p(90, -0.042)} ${p(90, 0.042)} ${p(72, 0.036)} ${p(72, -0.036)}`
}
const PLATES = Array.from({ length: N }, (_, i) => ({ points: plate(i), high: i >= N * 0.8 }))
</script>

<template>
  <div v-for="r in rows" :key="r.label" class="big-dial unit-ring" :class="{ cpu: r.label === 'CPU', hot: r.hot }" role="meter" :aria-label="r.label" :aria-valuenow="r.value" aria-valuemin="0" aria-valuemax="100" :title="r.title">
    <svg viewBox="0 0 200 200" aria-hidden="true">
      <circle cx="100" cy="100" r="98" class="glass" /><path class="rim" d="M30.7 169.3A98 98 0 1 1 169.3 169.3" />
      <polygon v-for="(p, i) in PLATES" :key="i" :points="p.points" :class="{ lit: i < (r.value / 100) * N, high: p.high }" />
      <path class="inner" d="M55.5 144.5A63 63 0 1 1 144.5 144.5" />
      <text x="100" y="113" class="num">{{ r.value }}</text><text x="100" y="135" class="unit">%</text>
      <path class="tag" d="M52 158h96l9 9v17l-9 9H52l-9-9v-17z" /><text x="100" y="182" class="name">{{ r.label }}</text>
    </svg>
  </div>
</template>
