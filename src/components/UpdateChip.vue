<script setup>
// On the top bar when a newer Castle is out. Official builds: "Update ready" - the notes can be
// read first, and Update now downloads the update, checks its signature, installs it and restarts
// Castle. Nothing is typed into the companion's session: the memory lives in the database, so a
// restart loses nothing. A member's own build: a quiet "X is out" that opens Settings > About (it
// updates with git pull, never by itself).
// With "Update by itself" on (Settings > About), an official build updates only when Castle has
// been left alone: nothing busy (busy.js) and no key, click or wheel for ten minutes. A countdown
// chip comes first, with Not now; any input or busy source stops it (autoupdate.js).
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { automationList, brainBusy, downloadsList, imageJobs, installCopies, onRoomBusy, onRoomWindow, providerSwitchStatus, updateCheck, updateDownload, updateInstall } from '../api/castle.js'
import { copiesChip, copiesLine } from './copies.js'
import { armed, createCountdown } from './autoupdate.js'
import { busyNow, busyTimes, quietSince, reportBusy, unsavedRooms, watchBackground } from './busy.js'
import { hearBusy, windowGone } from '../rooms/windowbusy.js'
import { useSweep } from '../composables/useSweep.js'
import { useSweepDev } from '../composables/useSweepDev.js'
import MarkdownText from './MarkdownText.vue'
import HelpTip from './HelpTip.vue'

const props = defineProps({
  // Settings > About > Update by itself
  auto: { type: Boolean, default: false },
})
const emit = defineEmits(['status', 'about'])
const status = ref(null)
const step = ref('')
const notesOpen = ref(false)
// another copy of Castle on this PC: said before an update, and as its own chip
const copies = ref(null)
let timer

// An update that failed is never tried again by itself (Update now still can); kept per version.
const FAILED_KEY = 'castle.update.failed'
function readFailed() {
  try {
    return localStorage.getItem(FAILED_KEY) ?? ''
  } catch {
    return ''
  }
}
const failedVersion = ref(readFailed())
function markFailed(version) {
  failedVersion.value = version ?? ''
  try {
    localStorage.setItem(FAILED_KEY, failedVersion.value)
  } catch {
    // remembered for this run only
  }
}

async function check() {
  try {
    status.value = await updateCheck()
    emit('status', status.value)
  } catch {
    // no update line
  }
}

// by hand: the first press says what would be lost, the second goes on
const unsaved = computed(() => unsavedRooms(busyNow().reasons).join(', '))
const sure = ref(false)
watch(unsaved, () => (sure.value = false), { flush: 'sync' })
async function pressUpdate() {
  if (unsaved.value && !sure.value) {
    sure.value = true
    return
  }
  const agreed = unsaved.value
  if (!(await updateNow(() => unsaved.value === agreed || !unsaved.value))) sure.value = !!unsaved.value && !step.value
}

// `may`: asked once the update is down, just before the restart. Work begun meanwhile puts it off, and
// the update stays down for the next try.
async function updateNow(may) {
  const version = status.value?.available
  try {
    step.value = 'Downloading the update…'
    await updateDownload()
    if (!may()) {
      step.value = ''
      return false
    }
    await updateInstall()
    return true
  } catch (reason) {
    markFailed(version)
    step.value = String(reason)
    return false
  }
}

// ---------- Update by itself ----------

const sweep = useSweep()
const sweepDev = useSweepDev()
watch(
  () => !!(sweep.cleaning.value || sweep.deepBusy.value || sweepDev.cleaning.value),
  (on) => reportBusy('sweep', on),
  { immediate: true },
)

const failed = computed(() => !!status.value?.available && failedVersion.value === status.value.available)
const isArmed = computed(() => armed({ status: status.value, on: props.auto, failed: failed.value }))
const gateInput = () => {
  const { busy } = busyNow()
  return {
    status: status.value,
    on: props.auto,
    failed: failed.value,
    step: step.value,
    busy,
    quietSince: quietSince({ busy, lastInput: busyTimes.lastInput, lastBusy: busyTimes.lastBusy }),
  }
}

let background = null
// The last look before the restart: pictures, automations, the provider, the brains and the downloads read again.
async function autoInstall() {
  await background?.refresh()
  const { busy } = busyNow()
  if (busy || !isArmed.value || step.value) return false
  const from = busyTimes.lastInput
  return updateNow(() => !busyNow().busy && busyTimes.lastInput === from)
}
const countdown = createCountdown({ install: autoInstall })
const counting = ref(false)
const secondsLeft = ref(0)
function tick() {
  const view = countdown.step(gateInput())
  counting.value = view.counting
  secondsLeft.value = view.secondsLeft
}
// Not now on the button's own pointerdown (or Enter/Space): the press is input too and stops the
// countdown at once, so a click would land on a chip already gone.
function notNow() {
  const view = countdown.notNow()
  counting.value = view.counting
  secondsLeft.value = view.secondsLeft
}

// Only while it could happen: the background is read and the clock ticks; off, nothing runs.
let clock
watch(
  isArmed,
  (on) => {
    clearInterval(clock)
    background?.stop()
    background = null
    if (!on) {
      tick()
      return
    }
    background = watchBackground({ images: imageJobs, automations: automationList, providerSwitch: providerSwitchStatus, brains: brainBusy, downloads: downloadsList })
    clock = setInterval(tick, 1000)
    tick()
  },
  { immediate: true },
)
// a busy source or an input stops a countdown at once, not on the next second
watch(
  () => [busyNow().busy, busyTimes.lastInput, step.value],
  () => isArmed.value && tick(),
)

const stops = []
onMounted(() => {
  for (const listening of [onRoomBusy(hearBusy), onRoomWindow((moved) => moved?.out === false && windowGone(moved.room))]) Promise.resolve(listening).then((stop) => stops.push(stop)).catch(() => {})
  installCopies().then((c) => (copies.value = c)).catch(() => {})
  check()
  timer = setInterval(check, 6 * 60 * 60 * 1000)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  clearInterval(clock)
  background?.stop()
  for (const stop of stops) stop?.()
})
</script>

<template>
  <div v-if="status?.available && status.canInstall" class="update">
    <template v-if="counting && !step">
      <span role="status">Updating to {{ status.available }} in {{ secondsLeft }} s</span>
      <button class="quiet" @pointerdown="notNow" @keydown.enter.space.prevent="notNow" @click="notNow">Not now</button>
      <HelpTip block text="Castle has been left alone for ten minutes with nothing running, so it updates by itself and restarts. Not now waits until you have been away again. Your memory, settings and keys stay as they are." />
    </template>
    <template v-else-if="!step">
      <span>Update ready: {{ status.available }}</span>
      <button v-if="status.notes" class="quiet" @click="notesOpen = !notesOpen">What's new</button>
      <span v-if="copiesLine(copies)" class="warn" :title="copiesLine(copies)">{{ copiesChip(copies) }}</span>
      <span v-if="sure" class="warn" role="alert">Unsaved work in {{ unsaved }} will be lost.</span>
      <button v-if="sure" class="quiet" @click="sure = false">Not now</button>
      <button @click="pressUpdate">{{ sure ? 'Update anyway' : 'Update now' }}</button>
      <HelpTip block text="Castle restarts on the new version. Your memory, settings and keys stay as they are." />
    </template>
    <template v-else>
      <span>{{ step }}</span>
    </template>
    <div v-if="notesOpen && !step && !counting" class="notes">
      <MarkdownText :text="status.notes" />
    </div>
  </div>
  <button v-else-if="status?.available" class="update own" :title="status.message" @click="emit('about')">Castle {{ status.available }} is out</button>
  <button v-else-if="copiesLine(copies)" class="update own warn" :title="copiesLine(copies)" @click="emit('about')">{{ copiesChip(copies) }} of Castle</button>
</template>

<style scoped>
.update {
  position: fixed;
  top: 8px;
  right: 110px;
  z-index: 40;
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 4px 10px;
  border: 1px solid var(--good);
  border-radius: 999px;
  background: linear-gradient(var(--panel-background), var(--panel-background)), var(--background);
  font-size: 12px;
}
.update.own {
  border-color: var(--line);
  color: var(--text-dim);
  cursor: pointer;
}
.update.own:hover {
  color: var(--text);
}
.warn {
  color: var(--warn, #e0b060);
}
.update.own.warn {
  border-color: var(--warn, #e0b060);
}
.notes {
  position: absolute;
  top: calc(100% + 8px);
  right: 0;
  width: min(420px, 80vw);
  max-height: 60vh;
  overflow: auto;
  padding: 12px 16px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: var(--panel-background);
  -webkit-backdrop-filter: blur(var(--glass-blur)); backdrop-filter: blur(var(--glass-blur));
}
button.quiet {
  background: transparent;
  color: var(--text);
}
button {
  padding: 2px 10px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: var(--good);
  color: #07142e;
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}
</style>
