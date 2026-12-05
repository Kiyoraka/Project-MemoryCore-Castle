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
  // the theme's close button (widgetplaces.js closeButton): it switches GAUGES off, as every card's does
  closeLook: { type: Object, default: () => ({ icon: 'x', label: 'Close' }) },
})
const emit = defineEmits(['close'])

const meters = ref({ cpu: 0, memory: 0 })
const drives = ref([])
const look = computed(() => (['energy', 'digital'].includes(lookOf(props.theme)) ? lookOf(props.theme) : 'speedometer'))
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
    <button type="button" class="dials-close" :data-tip="closeLook.label" aria-label="Switch off Gauges" @click.stop="emit('close')">
      <svg v-if="closeLook.icon === 'power'" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3.5v8" /><path d="M6.6 7.2a7.5 7.5 0 1 0 10.8 0" /></svg>
      <svg v-else viewBox="0 0 24 24" aria-hidden="true"><path d="M6.5 6.5l11 11M17.5 6.5l-11 11" /></svg>
    </button>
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
.dials-close {
  position: absolute;
  top: -4px;
  right: -6px;
  z-index: 2;
  display: grid;
  place-items: center;
  width: 24px;
  height: 24px;
  padding: 0;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: color-mix(in srgb, var(--panel-background) 85%, transparent);
  color: var(--text);
  opacity: 0;
  cursor: pointer;
  transition: opacity 0.2s ease;
}
.dials-close svg {
  width: 14px;
  height: 14px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
}
.stand-dials:hover .dials-close,
.stand-dials:focus-within .dials-close {
  opacity: 1;
  box-shadow: 0 0 8px color-mix(in srgb, var(--accent) 45%, transparent);
}
</style>
