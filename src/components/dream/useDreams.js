// DREAMS' one state for the whole window: HOME's card, the Dreams page and Settings show the same
// changes, and a dream that runs is running for all of them.
import { ref } from 'vue'
import { automationList, brainBusy, downloadsList, dreamAccept, dreamChanges, dreamDismiss, dreamNow, dreamUndo, dreamWaiting, getSettings, imageJobs, providerSwitchStatus, saveSettings } from '../../api/castle.js'
import { anyRuns, busyNow, busyTimes, quietSince, reportBusy } from '../busy.js'
import { dreamedWords, splitChanges } from './dreams.js'
import { anythingRuns, createNight } from './night.js'

const NAMED = 3 // the sections the card names, as the core's (dream.rs)

const waiting = ref(null) // how many wait; null until it is known
const titles = ref([]) // the newest sections they are about
const changes = ref(null) // every change; null until the page has read them
const dreaming = ref(false)
const pressing = ref(0) // the change being answered
const said = ref('')
const problem = ref('')
const night = ref(false) // Dream at night, as Settings keeps it
const page = ref('') // where the page was opened from: 'home' or 'settings'; '' while it is closed

async function readWaiting() {
  try {
    const now = await dreamWaiting()
    waiting.value = now.count
    titles.value = now.titles
  } catch {
    // the memory is not in its database, or it is asleep: the last count stays
  }
}

async function readChanges() {
  try {
    const read = await dreamChanges()
    if (changes.value === null) problem.value = ''
    changes.value = read
    const wait = splitChanges(changes.value).waiting
    waiting.value = wait.length
    titles.value = wait.slice(0, NAMED).map((c) => c.target)
  } catch (reason) {
    // changes already on show stay as they are
    if (changes.value === null) problem.value = String(reason)
  }
}

async function dream() {
  if (dreaming.value) return
  dreaming.value = true
  // an update that installs by itself would cut the dream off
  reportBusy('dream', true)
  said.value = ''
  problem.value = ''
  try {
    said.value = dreamedWords(await dreamNow())
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    dreaming.value = false
    reportBusy('dream', false)
  }
  await readChanges()
}

const ANSWERS = { accept: (id) => dreamAccept(id), dismiss: (id) => dreamDismiss(id), undo: (id) => dreamUndo(id) }

async function answer(change, press) {
  if (pressing.value) return
  pressing.value = change.id
  said.value = ''
  problem.value = ''
  try {
    await ANSWERS[press](change.id)
  } catch (reason) {
    problem.value = String(reason)
  }
  await readChanges()
  pressing.value = 0
}

async function setNight(on) {
  problem.value = ''
  try {
    const { settings } = await getSettings()
    await saveSettings({ ...settings, dreamAtNight: on })
    night.value = on
  } catch (reason) {
    problem.value = String(reason)
  }
}

function openPage(from = 'home') {
  page.value = from
  readChanges()
}

// ---------- the night's dream ----------

const NIGHT_KEY = 'castle.dream.night'
// kept here too, so a window that cannot store it still dreams once a night
let lastNight = ''
try {
  lastNight = localStorage.getItem(NIGHT_KEY) ?? ''
} catch {
  // remembered for this run only
}
function keepNight(day) {
  lastNight = day
  try {
    localStorage.setItem(NIGHT_KEY, day)
  } catch {
    // remembered for this run only
  }
}

const nightTick = createNight({
  state: () => {
    // a painting nobody saved must not keep every night's dream away
    const busy = anyRuns(busyNow().reasons)
    return { on: night.value, last: lastNight, busy: busy || dreaming.value, quietSince: quietSince({ busy, lastInput: busyTimes.lastInput, lastBusy: busyTimes.lastBusy }) }
  },
  runs: () => anythingRuns({ images: imageJobs, automations: automationList, providerSwitch: providerSwitchStatus, brains: brainBusy, downloads: downloadsList }),
  waiting: async () => (await dreamWaiting()).count,
  keep: keepNight,
  dream,
})

export function useDreams() {
  return { waiting, titles, changes, dreaming, pressing, said, problem, night, page, readWaiting, readChanges, dream, answer, setNight, openPage, closePage: () => (page.value = ''), nightTick }
}
