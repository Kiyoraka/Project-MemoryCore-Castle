<script setup>
// A room in a window of its own (room_window.rs): the same room component Castle's main window
// shows, alone in this window. The room draws itself again from the core, as it does when Castle
// reloads. Settings, Setup and the keys live in the main window, so asking for one brings the
// room back there.
import { computed, defineAsyncComponent, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { getSettings, onRoomWindowAsk, roomBusySay, roomWindowClose, roomWindowUnsaved } from '../api/castle.js'
import { busyNow, unsavedRooms } from '../components/busy.js'
import { wearTheme } from '../browser/theme.js'
import { canMoveOut } from './roomwindow.js'
import { sayBusy } from './windowbusy.js'

const props = defineProps({
  // { view: 'room', room }
  initial: { type: Object, required: true },
})

const VIEWS = {
  chat: defineAsyncComponent(() => import('../views/ChatRoomView.vue')),
  dev: defineAsyncComponent(() => import('../views/DevView.vue')),
  story: defineAsyncComponent(() => import('../views/StoryView.vue')),
  studio: defineAsyncComponent(() => import('../views/StudioView.vue')),
}

const READ_EVERY_MS = 10000

const room = canMoveOut(props.initial?.room) ? props.initial.room : ''
const view = room ? VIEWS[room] : null
const companion = ref('Your companion')
const cli = ref('claude')
const member = ref('')
// the settings as last read: a change bumps the stamp the rooms watch, and wears a new theme
const stamp = ref(0)
const problem = ref('')
let seen = ''
let worn
let timer
let stopSaying

async function read() {
  let answer
  try {
    answer = await getSettings()
  } catch {
    return // the names stay as they were
  }
  const text = JSON.stringify(answer?.settings ?? {})
  if (text === seen) return
  if (seen) stamp.value += 1
  seen = text
  companion.value = answer.companionLabel || companion.value
  cli.value = answer.settings?.cli || 'claude'
  member.value = answer.settings?.memberName ?? ''
  if (answer.settings?.theme !== worn) {
    worn = answer.settings?.theme
    await wearTheme(worn).catch(() => {})
  }
}

// each room is given what the main window gives it
const given = computed(() => {
  const all = { visible: true, companion: companion.value }
  if (room === 'chat') return { ...all, settingsStamp: stamp.value }
  if (room === 'dev') return { ...all, cli: cli.value, settingsStamp: stamp.value }
  if (room === 'story') return { ...all, cli: cli.value, member: member.value }
  return { ...all, stamp: stamp.value } // studio
})

// Settings, Setup and the keys open in the main window: the room goes back there first.
async function back(anyway) {
  try {
    await roomWindowClose(room, anyway === true)
  } catch (reason) {
    problem.value = String(reason)
  }
}

// Work only this page has (STUDIO's painting): the window asks before it closes over it.
const unsaved = computed(() => unsavedRooms(busyNow().reasons).join(', '))
const asking = ref(false)
watch(unsaved, (names) => {
  if (!names) asking.value = false
  if (room) roomWindowUnsaved(!!names).catch(() => {})
}, { immediate: true, flush: 'sync' })
let stopAsking

onMounted(async () => {
  onRoomWindowAsk(() => {
    asking.value = !!unsaved.value
    // the core hears that this page is alive and asks
    roomWindowUnsaved(asking.value).catch(() => {})
  }).then((stop) => (stopAsking = stop)).catch(() => {})
  if (room) stopSaying = sayBusy(room, roomBusySay)
  await read()
  timer = setInterval(read, READ_EVERY_MS)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  stopSaying?.()
  stopAsking?.()
})
</script>

<template>
  <main class="room-window">
    <p v-if="problem" class="room-window-problem" role="alert">{{ problem }}</p>
    <div v-if="asking" class="room-window-ask" role="alertdialog" aria-label="Unsaved work" @keydown.esc="asking = false">
      <span>{{ unsaved }} has unsaved work. Closing this window loses it.</span>
      <button autofocus @click="asking = false">Keep it open</button>
      <button class="danger" @click="back(true)">Close without saving</button>
    </div>
    <component :is="view" v-if="view" v-bind="given" @settings="back()" @setup="back()" @keys="back()" />
    <p v-else class="room-window-problem" role="alert">This room stays in Castle.</p>
  </main>
</template>

<style>
/* this window has no App.vue around it: what the rooms lean on from there */
:root {
  --bar-height: 48px;
  --wallpaper: none;
  --wallpaper-position: center;
  --scrollbar-thumb: var(--line);
  --scrollbar-track: transparent;
  --scrollbar-width: thin;
  --control-accent: var(--accent);
  --color-scheme: dark;
  color-scheme: var(--color-scheme);
  accent-color: var(--control-accent);
}
* {
  scrollbar-width: var(--scrollbar-width);
  scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);
}
html,
body,
#app {
  height: 100%;
  margin: 0;
  overflow: hidden;
}
body {
  background: var(--background);
  color: var(--text);
  font-family: -apple-system, 'Segoe UI', system-ui, sans-serif;
}
.room-window {
  position: relative;
  height: 100%;
  background-color: var(--background);
  background-image: var(--wallpaper);
  background-position: var(--wallpaper-position);
  background-size: cover;
  background-repeat: no-repeat;
}
.room-window-ask {
  position: absolute;
  z-index: 6;
  top: 8px;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
  box-sizing: border-box;
  width: max-content;
  max-width: calc(100% - 24px);
  padding: 10px 14px;
  border: 1px solid var(--warn, #e0b060);
  border-radius: 10px;
  background: linear-gradient(var(--panel-background), var(--panel-background)), var(--background);
  box-shadow: 0 8px 30px rgb(0 0 0 / 40%);
}
.room-window-ask button {
  padding: 6px 12px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
.room-window-ask .danger {
  border-color: var(--bad);
  color: var(--bad);
}
.room-window-problem {
  position: absolute;
  z-index: 5;
  top: 8px;
  left: 50%;
  transform: translateX(-50%);
  margin: 0;
  padding: 6px 12px;
  border: 1px solid var(--bad);
  border-radius: 8px;
  background: var(--panel-background);
  color: var(--bad);
}
</style>
