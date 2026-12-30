// Is anything at work in Castle? One place that gathers it, for "Update by itself" (autoupdate.js):
// an update restarts Castle, and a restart stops whatever runs - a companion mid-answer, a DEV tab
// mid-commit, a picture being drawn, an automation, a Sweep clean.
//
// Every source sets one flag here, under its own key:
//   chat:<room>:<n>      a Chat (main, STORY, a DEV tab...): the companion is working, or the member
//                        sent a message it has not answered yet (ChatView.vue)
//   dev:<slot>:<what>    a DEV tab says it is busy: the window event `castle-dev-busy`
//                        { slot, busy, what? } (what defaults to 'tab': the Run console or a commit
//                        can send their own)
//   images               a picture request queued or drawing (ComfyUI or any other way)
//   automations          an automation run, or its delivery, still going
//   switch               the companion's provider being switched
//   brains               a brain of BRAIN at work: a reply, Reality's task, a story's next beat (brain_busy)
//   downloads            a file or video coming down in BROWSER, or waiting its turn
//   sweep                a Sweep clean, Deep clean or Developer clean
//   unsaved:<room>       work that is only in the page: PHOTO, PAINT, MUSIC, SCRIPTORIUM (useUnsaved.js)
//   window:<room>:<key>  any of these in a room that has a window of its own (rooms/windowbusy.js)
// and `lastInput` is the time of the member's last key, click or wheel anywhere in Castle's window.
// The pure parts are exported for the tests; the reactive store is what UpdateChip reads.
import { reactive } from 'vue'
import { isMarker } from './chatItems.js'

/** A message the companion has not answered after this long no longer counts (a session gone quiet). */
export const ANSWER_WAIT_MS = 10 * 60 * 1000

const IMAGE_ACTIVE = new Set(['queued', 'working', 'switching'])
const DOWNLOAD_ACTIVE = new Set(['queued', 'running', 'native'])
const AUTOMATION_ACTIVE = new Set(['running', 'sending', 'delivery_sending'])

// ---------- The pure parts ----------

/**
 * True while a message the member sent in this chat waits for the companion's answer: the newest
 * entry is the member's own (sending, queued or read, never "Not sent"), or messages wait in the
 * queue. Only while the session runs, and for ANSWER_WAIT_MS at most.
 */
export function awaitingAnswer(entries = [], { running = true, now = Date.now(), pending = 0 } = {}) {
  if (!running) return false
  if (pending > 0) return true
  const newest = (entries ?? []).findLast((entry) => !isMarker(entry))
  if (newest?.role !== 'member' || newest.notSent) return false
  const at = Date.parse(newest.at ?? '')
  return Number.isNaN(at) || now - at < ANSWER_WAIT_MS
}

/**
 * The companion's newest words when nothing came after them (no tool step, no line of the member's) and they were said
 * after `since`: a mark that changes with every new answer, or ''. Words said between two tools count once they rest.
 */
export function restingWords(entries = [], since = 0) {
  const newest = (entries ?? []).findLast((entry) => !isMarker(entry))
  if (newest?.role !== 'companion' || !(Date.parse(newest.at ?? '') > since)) return ''
  return `${newest.id ?? ''} ${newest.at}`
}

/**
 * What a Chat reports: its own busy, except that a chat that was busy stays busy while Castle is
 * hidden (its record is not read then, so "done" could only be a guess) until it is seen again.
 */
export const heldBusy = ({ on, was, visible }) => !!(on || (was && !visible))

/** A picture request still queued or drawing (image_jobs). */
export const imagesBusy = (jobs) => (Array.isArray(jobs) ? jobs : []).some((job) => IMAGE_ACTIVE.has(job?.phase))

/** An automation whose newest run, or its delivery, is still going (automation_list). */
export const automationsBusy = (list) => (Array.isArray(list?.jobs) ? list.jobs : []).some((job) => AUTOMATION_ACTIVE.has(job?.lastStatus))

/** A file or a video is coming down, or waits its turn (downloads_list). */
export const downloadsBusy = (items) => (Array.isArray(items) ? items : []).some((item) => DOWNLOAD_ACTIVE.has(item?.state))

/** A brain is at work (brain_busy). */
export const brainsBusy = (said) => said === true

/** The companion's provider is being switched (provider_switch_status). */
export const switchBusy = (state) => state?.phase === 'switching'

/** Every flag that is on, by key, sorted: { busy, reasons }. */
export function combineBusy(flags = {}) {
  const reasons = Object.keys(flags)
    .filter((key) => flags[key])
    .sort()
  return { busy: reasons.length > 0, reasons }
}

/** The rooms with work that is not saved, as the member knows them: ['PAINT', 'PHOTO']. */
export const unsavedRooms = (reasons = []) => [...new Set(reasons.map((key) => key.match(/(?:^|:)unsaved:(.+)$/)?.[1]?.toUpperCase()).filter(Boolean))].sort()

/** Whether anything runs, leaving out work that only waits to be saved: an update would lose it, a dream does not touch it. */
export const anyRuns = (reasons = []) => reasons.some((key) => !/(?:^|:)unsaved:/.test(key))

/**
 * Since when Castle has been quiet: now while anything is busy, else the later of the last input
 * and the moment the last busy source ended. Input and busy both start the quiet over.
 */
export function quietSince({ busy, lastInput = 0, lastBusy = 0, now = Date.now() }) {
  return busy ? now : Math.max(lastInput, lastBusy)
}

/** The `castle-dev-busy` event's key and value, or null when its detail names no slot. */
export function devFlag(detail) {
  if (detail?.slot === undefined || detail?.slot === null) return null
  return { key: `dev:${detail.slot}:${detail.what ?? 'tab'}`, on: !!detail.busy }
}

// ---------- The store ----------

/** Every busy flag, by key (only the ones that are on are kept). */
export const busyFlags = reactive({})
/** lastInput: the member's last key, click or wheel; lastBusy: when a busy source last ended. */
export const busyTimes = reactive({ lastInput: Date.now(), lastBusy: 0 })

let chats = 0
/** A key of its own for each Chat on screen (two of the same room never clear each other). */
export const chatBusyKey = (room) => `chat:${room ?? 'main'}:${++chats}`

/** One source says it is busy or not. */
export function reportBusy(key, on, at = Date.now()) {
  if (on) {
    // said again while it is on (a room's own window does), it begins nothing new
    if (!busyFlags[key]) busyTimes.lastBusy = at
    busyFlags[key] = true
  } else if (busyFlags[key]) {
    delete busyFlags[key]
    busyTimes.lastBusy = at
  }
}

/** { busy, reasons } now. */
export const busyNow = () => combineBusy(busyFlags)

/** The member touched Castle. */
export function noteInput(at = Date.now()) {
  busyTimes.lastInput = at
}

const INPUTS = ['keydown', 'pointerdown', 'wheel']
const onInput = () => noteInput()
const onDevBusy = (event) => {
  const flag = devFlag(event?.detail)
  if (flag) reportBusy(flag.key, flag.on)
}

/** Listens on Castle's window for input and for DEV tabs' busy event. Returns the way to stop. */
export function attachWindow(target) {
  if (!target?.addEventListener) return () => {}
  for (const name of INPUTS) target.addEventListener(name, onInput, { capture: true, passive: true })
  target.addEventListener('castle-dev-busy', onDevBusy)
  return () => {
    for (const name of INPUTS) target.removeEventListener(name, onInput, { capture: true })
    target.removeEventListener('castle-dev-busy', onDevBusy)
  }
}

// Listening starts with the first import (ChatView, early in the window's life), so no input and
// no DEV tab's word is missed before the update chip mounts.
if (typeof window !== 'undefined') attachWindow(window)

/**
 * The sources Castle only knows by asking (pictures, automations, a provider switch, a brain at work, downloads), read now and
 * every `every` ms until stopped. `sources` maps each key to an async reader; a reader that fails
 * counts as not busy (no database, no automation running).
 */
export function watchBackground(sources, { every = 30 * 1000, report = reportBusy } = {}) {
  const read = {
    images: [sources.images, imagesBusy],
    automations: [sources.automations, automationsBusy],
    switch: [sources.providerSwitch, switchBusy],
    brains: [sources.brains, brainsBusy],
    downloads: [sources.downloads, downloadsBusy],
  }
  async function refresh() {
    await Promise.all(
      Object.entries(read).map(async ([key, [reader, test]]) => {
        if (!reader) return
        let on = false
        try {
          on = test(await reader())
        } catch {
          on = false
        }
        report(key, on)
      }),
    )
  }
  refresh()
  const timer = setInterval(refresh, every)
  return {
    refresh,
    stop() {
      clearInterval(timer)
      for (const key of Object.keys(read)) report(key, false)
    },
  }
}
