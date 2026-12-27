<script setup>
// RAM, CPU and DISK as an instrument cluster, drawn inside Castle's own GAUGES card, so it drags, snaps,
// resizes and switches off like every other card.
import BigDial from '../../../components/widgets/BigDial.vue'
import { useMeters } from '../../stage/meters.js'
const props = defineProps({ visible: { type: Boolean, default: true } })
const rows = useMeters(() => props.visible)
const KIND = { RAM: 'memory', CPU: 'cpu', DISK: 'disk' }
</script>

<template>
  <BigDial v-for="r in rows" :key="r.label" :value="r.value" :label="r.label" :kind="KIND[r.label]" :hot="r.hot" :title="r.title" />
</template>
