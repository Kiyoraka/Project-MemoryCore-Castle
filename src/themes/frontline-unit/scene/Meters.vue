<script setup>
// RAM, CPU and DISK as three armour plates with a slanted bar each, inside Castle's own GAUGES card. In a wide
// card they stand side by side; in a tall one they stack.
import { useMeters } from '../../stage/meters.js'
const props = defineProps({ visible: { type: Boolean, default: true } })
const rows = useMeters(() => props.visible)
const N = 16
</script>

<template>
  <div v-for="r in rows" :key="r.label" class="unit-plate" :class="[r.label.toLowerCase(), { hot: r.hot }]" role="meter" :aria-label="r.label" :aria-valuenow="r.value" aria-valuemin="0" aria-valuemax="100" :title="r.title">
    <span class="name">{{ r.label }}</span><span class="num">{{ r.value }}<small>%</small></span>
    <span class="bar" aria-hidden="true"><i v-for="n in N" :key="n" :class="{ lit: n <= Math.round((r.value / 100) * N), high: n > N * 0.8 }"></i></span>
  </div>
</template>
