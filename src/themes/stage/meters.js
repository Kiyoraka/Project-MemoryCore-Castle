// CPU, RAM and DISK for a stage theme's own dials, read the way Castle's GAUGES card reads them and only
// while HOME is on screen. DISK is the fullest drive; `diskLines` lists them all, for its tooltip.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { diskDrives, systemMeters } from '../../api/castle.js'
import { driveName, freeLine, usedPercent } from '../../components/widgets/disks.js'

// [{ percent, line }], the fullest drive first
export function diskRows(drives) {
  return drives
    .map((d) => {
      const percent = usedPercent(d.total, d.free)
      return { percent, line: `${driveName(d.mount)} ${percent}% - ${freeLine(d)}` }
    })
    .sort((a, b) => b.percent - a.percent)
}

// visible: a function, so the caller's prop stays live
export function useMeters(visible) {
  const meters = ref({ cpu: 0, memory: 0 })
  const drives = ref([])
  const on = () => visible() && document.visibilityState === 'visible'
  const readMeters = async () => {
    if (on()) meters.value = await systemMeters().catch(() => meters.value)
  }
  const readDisks = async () => {
    if (on()) drives.value = await diskDrives().catch(() => drives.value)
  }
  const readAll = () => {
    readMeters()
    readDisks()
  }
  let timers = []
  watch(visible, (now) => now && readAll())
  onMounted(() => {
    readAll()
    timers = [setInterval(readMeters, 3000), setInterval(readDisks, 30000)]
  })
  onBeforeUnmount(() => timers.forEach(clearInterval))

  const disks = computed(() => diskRows(drives.value))
  const rows = computed(() =>
    [
      { label: 'RAM', value: meters.value.memory, hot: 90 },
      { label: 'CPU', value: meters.value.cpu, hot: 90 },
      { label: 'DISK', value: disks.value[0]?.percent, hot: 95, title: disks.value.map((d) => d.line).join('\n') },
    ].map((r) => {
      const value = Math.round(r.value || 0)
      return { ...r, value, hot: value >= r.hot, title: r.title || `${r.label} ${value}%` }
    }),
  )
  return rows
}
