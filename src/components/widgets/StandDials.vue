<script setup>
// The meters a theme stands alone down HOME's side (theme.json standDials: { right, top }), with no card
// behind them: CPU and RAM as GaugeWidget reads them, and DISK as the fullest drive as DisksWidget reads
// them (every drive named when hovered). They read only while HOME is on screen.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { diskDrives, systemMeters } from '../../api/castle.js'
import BigDial from './BigDial.vue'
import { driveName, freeLine, usedPercent } from './disks.js'
import { lookOf } from './gaugelook.js'
import { placeStyle } from '../../themes/loader.js'

const props = defineProps({
  theme: { type: Object, default: null },
  visible: { type: Boolean, default: true },
})

const meters = ref({ cpu: 0, memory: 0 })
const drives = ref([])
const look = computed(() => (lookOf(props.theme) === 'energy' ? 'energy' : 'speedometer'))
const fullest = computed(() => {
  const rows = drives.value.map((d) => ({ name: driveName(d.mount), percent: usedPercent(d.total, d.free), line: freeLine(d) }))
  return rows.sort((a, b) => b.percent - a.percent)[0] ?? null
})
const diskTitle = computed(() => drives.value.map((d) => `${driveName(d.mount)} ${usedPercent(d.total, d.free)}% - ${freeLine(d)}`).join('\n'))

let meterTimer
let diskTimer
async function readMeters() {
  if (!props.visible || document.visibilityState !== 'visible') return
  meters.value = await systemMeters().catch(() => meters.value)
}
async function readDisks() {
  if (!props.visible || document.visibilityState !== 'visible') return
  drives.value = await diskDrives().catch(() => drives.value)
}
watch(() => props.visible, (on) => {
  if (on) {
    readMeters()
    readDisks()
  }
})
onMounted(() => {
  readMeters()
  readDisks()
  meterTimer = setInterval(readMeters, 3000)
  diskTimer = setInterval(readDisks, 30000)
})
onBeforeUnmount(() => {
  clearInterval(meterTimer)
  clearInterval(diskTimer)
})
</script>

<template>
  <div v-show="visible" class="stand-dials" :style="placeStyle(theme?.standDials ?? {})">
    <BigDial :value="meters.cpu" label="CPU" kind="cpu" :look="look" :hot="meters.cpu >= 90" />
    <BigDial :value="meters.memory" label="RAM" kind="memory" :look="look" :hot="meters.memory >= 90" />
    <BigDial :value="fullest?.percent ?? 0" label="DISK" kind="disk" :look="look" :hot="(fullest?.percent ?? 0) >= 95" :title="diskTitle" />
  </div>
</template>

<style scoped>
.stand-dials {
  position: absolute;
  z-index: 5;
  display: flex;
  flex-direction: column;
  gap: 14px;
  pointer-events: auto;
}
</style>
