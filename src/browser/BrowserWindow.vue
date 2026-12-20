<script setup>
// The browser, the Keep's way: the BROWSER window's own page (browser.rs, webview `browser-ui`), or
// the BROWSER room inside Castle (`embedded`, Settings > Rooms > BROWSER > Browser opens). Chips for
// the tabs (each with Open on the right and its x), the pages side by side as one group chip with its
// list, then the panes, each with its own toolbar (PaneBar.vue). This page measures the box under each
// pane's toolbar and the core puts that tab's web page there (browser_show); while a list or a sheet is
// open over the pages, or the room is not in front, every page hides. A chip dragged past the room's
// edge (or Move to a new window) takes its tab into a window of its own (browser_out.rs); its chip
// stays here, dimmer, and brings that window forward.
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import {
  browserBeside,
  browserClose,
  browserDangerBack,
  browserDangerOpen,
  browserDragEnd,
  browserDragStart,
  browserGo,
  browserImportBookmarks,
  browserImportHistory,
  browserImportPasswords,
  browserNewTab,
  browserOpen,
  browserOutFocus,
  browserPasswordGuide,
  browserPhoneView,
  browserPopIn,
  browserPopOut,
  browserShow,
  browserState,
  browserSwitch,
  browserTranslateSettings,
  browserUnpane,
  browserWelcome,
  browserWelcomeAnswer,
  browserWidths,
  bookmarksAll,
  bookmarksBringChrome,
  devServers,
  downloadsList,
  getSettings,
  onBrowserDragEnded,
  onBrowserPoppedIn,
  onBrowserState,
  onDownloadsState,
} from '../api/castle.js'
import { isMac } from '../platform.js'
import GlassSelect from '../components/GlassSelect.vue'
import DangerScreen from './DangerScreen.vue'
import DownloadsSheet from './DownloadsSheet.vue'
import PaneBar from './PaneBar.vue'
import PasswordsSheet from './PasswordsSheet.vue'
import { HOME, barOf, besideSheet, boundsOf, chipCount, chipTitle, columnsOf, dlRing, dragPast, dragWidths, groupOf, homeView, libraryTiles, nearEdge, newTabShortcuts, onScreen, outChips, signInHint, singleTabs } from './browserview.js'
import { wearTheme } from './theme.js'
import { STEPS, doneLine, offeredStep, stepNumber, stepWords } from './browser_welcome.js'

// inside Castle: a room of the main window; `visible` is false while another room or a sheet is in front
const props = defineProps({
  embedded: { type: Boolean, default: false },
  visible: { type: Boolean, default: true },
})

const tabs = ref({ list: [], active: null, panes: [], widths: [], phoneView: true })
const problem = ref('')
const servers = ref([])
const newTab = ref('shortcuts')
// the member's companion, by name, for each pane's Read this
const companion = ref('Your companion')
// Block ads on: each pane shows This was an ad
const adsOn = ref(false)
let stop = null

// the home's own tabs: a tab in a window of its own is never a pane here, only a dim chip
const home = computed(() => homeView(tabs.value))
const current = computed(() => home.value.list.find((t) => t.id === home.value.active) ?? null)
const shortcuts = computed(() => newTabShortcuts(servers.value, newTab.value))
const hint = computed(() => signInHint(current.value?.url ?? ''))

async function act(work) {
  problem.value = ''
  try {
    await work()
  } catch (reason) {
    problem.value = String(reason)
  }
}

// ---------- the chips and the group ----------
const group = computed(() => groupOf(home.value))
const singles = computed(() => singleTabs(home.value))
const shownIds = computed(() => onScreen(home.value))
const shownTabs = computed(() => shownIds.value.map((id) => home.value.list.find((t) => t.id === id)).filter(Boolean))
const outs = computed(() => outChips(tabs.value.list))
const many = computed(() => shownTabs.value.length > 1)
const groupFocus = ref(null)
watch(
  () => tabs.value.active,
  (id) => {
    if (group.value?.ids.includes(id)) groupFocus.value = id
  },
)
const pick = (id) => act(() => browserSwitch(id))
const pickGroup = () => pick(group.value.ids.includes(groupFocus.value) ? groupFocus.value : group.value.ids[0])
const close = (id) => act(() => browserClose(id))
const add = () => act(() => browserOpen(null))
// a private tab: keeps nothing (Ctrl+Shift+T)
const addPrivate = () => act(() => browserOpen(null, true))
const beside = (id) => act(() => browserBeside(id))
const phoneView = () => act(() => browserPhoneView(!tabs.value.phoneView))
// the group chip's list: its pages, each with Take out
const groupMenu = ref(false)
watch(groupMenu, (open) => overlay('group-menu', open))
watch(group, (g) => {
  if (!g) groupMenu.value = false
})
const takeOut = (id) => act(() => browserUnpane(id))
// the Passwords sheet: the pages step aside while it is open
const passwordsOpen = ref(false)
// a side panel (Passwords, Downloads) leaves the pages beside it: they end where it begins
const sheetEl = ref(null)
watch(passwordsOpen, schedule)
// the downloader: its panel (a pasted link, or a video page's button with its tab), the chip's ring
const dlOpen = ref(false)
const dlStart = ref(null)
const dlItems = ref([])
const dlRingAt = computed(() => dlRing(dlItems.value))
watch(dlOpen, schedule)
let stopDownloads = null
async function openDownloads(start = null) {
  // already open with another start: opened afresh, so the sheet reads the new one
  if (dlOpen.value && start) {
    dlOpen.value = false
    await nextTick()
  }
  passwordsOpen.value = false
  dlStart.value = start
  dlOpen.value = true
}
defineExpose({ openDownloads })
// a column's x: the tab stays open as a chip, the column goes
const closeColumn = (id) => act(() => browserUnpane(id))
function focusPane(id) {
  if (id !== tabs.value.active) act(() => browserSwitch(id))
}

// ---------- the panes: columns, grips, and where each page goes ----------
const shares = ref([])
watch(
  () => tabs.value.widths,
  (w) => (shares.value = [...(w ?? [])]),
  { immediate: true },
)
const gridColumns = computed(() => columnsOf(many.value ? shares.value : []))
const panesEl = ref(null)
let dragging = null
function grab(event, at) {
  dragging = { at, x: event.clientX, start: [...shares.value] }
  event.target.setPointerCapture(event.pointerId)
}
function drag(event) {
  if (!dragging) return
  shares.value = dragWidths(dragging.start, dragging.at, event.clientX - dragging.x, panesEl.value?.clientWidth ?? 0, 0.15)
}
function release() {
  if (!dragging) return
  dragging = null
  act(() => browserWidths([...shares.value]))
}

// the boxes the pages go into, measured; while something is open over the pages they all hide
const pageEls = new Map()
const overlays = reactive(new Set())
function overlay(key, on) {
  if (on) overlays.add(key)
  else overlays.delete(key)
}
let frame = 0
let boxes = null
function schedule() {
  if (frame) return
  frame = requestAnimationFrame(() => {
    frame = 0
    place()
  })
}
function place() {
  const hidden = overlays.size > 0 || (props.embedded && !props.visible)
  const placed = hidden
    ? []
    : shownTabs.value
        .filter((t) => t.url && !t.danger)
        .map((t) => {
          const box = besideSheet(boundsOf(pageEls.get(t.id)?.getBoundingClientRect()), sheetEl.value?.$el?.getBoundingClientRect?.())
          return box ? { id: t.id, ...box } : null
        })
        .filter(Boolean)
  browserShow(placed).catch(() => {})
}
function pageEl(id, el) {
  const before = pageEls.get(id)
  if (before) boxes?.unobserve(before)
  if (el) {
    pageEls.set(id, el)
    boxes?.observe(el)
  } else pageEls.delete(id)
  schedule()
}
watch([tabs, () => overlays.size, () => props.visible, shares], schedule, { deep: true })

// ---------- the bookmarks bar ----------
const marks = ref([])
const bar = computed(() => barOf(marks.value))
const openFolder = ref('')
const folderShown = computed(() => bar.value.folders.find((f) => f.name === openFolder.value) ?? null)
watch(folderShown, (f) => overlay('folder', Boolean(f)))
const chromeProfiles = ref([])
async function readMarks() {
  marks.value = await bookmarksAll().catch(() => [])
}
function openMark(url) {
  openFolder.value = ''
  // the home's tab in front; with every tab out, a new home tab (never a page in a window of its own)
  const id = home.value.active
  act(() => (id == null ? browserOpen(url) : browserGo(url, id)))
}
const bringChrome = (profile = null) =>
  act(async () => {
    const done = await bookmarksBringChrome(profile)
    chromeProfiles.value = done.profiles ?? []
    if (!chromeProfiles.value.length) await readMarks()
  })

// ---------- translation settings, shared by the panes ----------
const translating = ref({ languages: [], language: 'en', sites: [], canTranslate: false, canKeepSites: false, bubbleWay: '' })
async function readTranslating() {
  translating.value = await browserTranslateSettings().catch(() => translating.value)
}

// ---------- the first-open welcome, one step at a time on the new tab ----------
const welcome = ref(null)
const welcomeBusy = ref(false)
const welcomeSaid = ref('')
const profile = ref('')
const guided = ref(false)
const shownStep = computed(() => (welcome.value ? offeredStep(welcome.value.answers, welcome.value.chrome) : null))
const words = computed(() => stepWords(shownStep.value, welcome.value?.companion))

async function readWelcome() {
  try {
    welcome.value = await browserWelcome()
    profile.value = profile.value || welcome.value.profiles?.[0]?.folder || ''
  } catch {
    welcome.value = null
  }
}

async function answer(kind) {
  const s = shownStep.value
  if (!s) return
  welcomeBusy.value = true
  problem.value = ''
  try {
    if (kind === 'skip') await browserWelcomeAnswer(s, 'skip')
    else if (s === 'history') welcomeSaid.value = doneLine(s, await browserImportHistory(profile.value))
    else if (s === 'bookmarks') welcomeSaid.value = doneLine(s, await browserImportBookmarks(profile.value))
    else if (s === 'passwords') {
      const done = await browserImportPasswords(guided.value)
      if (!done) return
      welcomeSaid.value = doneLine(s, done)
    } else await browserWelcomeAnswer(s, 'yes')
    if (kind === 'skip') welcomeSaid.value = ''
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    welcomeBusy.value = false
    await readWelcome()
  }
}

async function askGuide() {
  problem.value = ''
  try {
    await browserPasswordGuide()
    guided.value = true
    welcomeSaid.value = `${welcome.value?.companion ?? 'Your companion'} is ready to guide you in HOME's chat.`
  } catch (reason) {
    problem.value = String(reason)
  }
}

// ---------- the new tab's lists ----------
const library = ref({ visited: [], marks: [] })
async function refreshNewTab() {
  try {
    servers.value = await devServers()
  } catch {
    servers.value = []
  }
  library.value = libraryTiles(await browserNewTab().catch(() => null))
}
const openShortcut = (url, id) => act(() => browserGo(url, id))
watch(
  () => current.value && !current.value.url,
  async (blank) => {
    if (!blank) return
    await readWelcome()
    if (newTab.value === 'artifacts' && !shownStep.value) return openShortcut(shortcuts.value[0]?.url, current.value.id)
    await refreshNewTab()
    await nextTick()
    paneRefs.get(current.value?.id)?.selectAddress()
  },
)

// ---------- keys: Ctrl/Cmd T a new tab, W closes the tab in front, L its address ----------
const paneRefs = new Map()
function paneRef(id, el) {
  if (el) paneRefs.set(id, el)
  else paneRefs.delete(id)
}
function onKey(event) {
  const mod = isMac ? event.metaKey : event.ctrlKey
  if (!mod || (props.embedded && !props.visible)) return
  const key = event.key.toLowerCase()
  if (key === 't') event.shiftKey ? addPrivate() : add()
  else if (key === 'w' && current.value) close(current.value.id)
  else if (key === 'l') paneRefs.get(current.value?.id)?.selectAddress()
  else return
  event.preventDefault()
}

// ---------- a chip dragged out into a window of its own ----------
const rootEl = ref(null)
// the chip whose spot shows a dashed outline while it is dragged ('group' or a tab id)
const lifted = ref('')
// the room's edge glowing in the accent while a chip is dragged near or past it
const edge = ref('')
// the press on a chip: where it went down, its tabs and key, whether it became a drag, its start
let press = null
// the click that follows a drag never picks the tab
let wasDrag = false
function chipDown(event, ids, key) {
  if (event.button !== 0) return
  press = { x: event.clientX, y: event.clientY, ids, key, lifted: false, started: null }
  try {
    event.currentTarget.setPointerCapture(event.pointerId)
  } catch {
    // the drag still works inside the window
  }
  window.addEventListener('pointermove', chipMove)
  window.addEventListener('pointerup', chipUp)
  window.addEventListener('pointercancel', chipUp)
}
function chipMove(event) {
  if (!press) return
  const at = { x: event.clientX, y: event.clientY }
  if (!press.lifted) {
    if (!dragPast(press, at)) return
    press.lifted = true
    lifted.value = String(press.key)
    press.started = browserDragStart(press.ids, HOME).then(
      () => true,
      (reason) => {
        problem.value = String(reason)
        return false
      },
    )
  }
  edge.value = nearEdge(rootEl.value?.getBoundingClientRect(), at)
}
/** The press over: its listeners gone and the chip back in its spot. Returns the press it ended. */
function settleDrag() {
  window.removeEventListener('pointermove', chipMove)
  window.removeEventListener('pointerup', chipUp)
  window.removeEventListener('pointercancel', chipUp)
  const was = press
  press = null
  lifted.value = ''
  edge.value = ''
  return was
}
async function chipUp() {
  const was = settleDrag()
  if (!was?.lifted) return
  wasDrag = true
  setTimeout(() => (wasDrag = false), 0)
  // the card is up first, so the drop always finds its drag
  if (await was.started) act(() => browserDragEnd(HOME))
}
/** A chip's click, unless it ended a drag. */
function tap(then) {
  if (wasDrag) return (wasDrag = false)
  then()
}
// the right-click menu: { x, y, ids, window } (window set for a chip that is out)
const chipMenu = ref(null)
watch(chipMenu, (open) => overlay('chip-menu', Boolean(open)))
function openMenu(event, ids, win = '') {
  chipMenu.value = { x: Math.min(event.clientX, window.innerWidth - 210), y: Math.min(event.clientY, window.innerHeight - 90), ids: [...ids], window: win }
}
const closeMenu = () => (chipMenu.value = null)
/** Move to a new window: the tab (or the whole group) into a window at the place one was last left. */
function moveOut() {
  const ids = chipMenu.value?.ids ?? []
  closeMenu()
  act(() => browserPopOut(ids, false))
}
function bringBack() {
  const win = chipMenu.value?.window
  closeMenu()
  if (win) act(() => browserPopIn(win))
}
/** A chip that is out pressed: its window comes forward. */
const focusOut = (win) => act(() => browserOutFocus(win))
let stopPoppedIn = null
let stopDragEnded = null

onMounted(async () => {
  if (!props.embedded) document.title = 'MemoryCore · Browser'
  boxes = new ResizeObserver(schedule)
  for (const el of pageEls.values()) boxes.observe(el)
  window.addEventListener('resize', schedule)
  window.addEventListener('keydown', onKey)
  stop = await onBrowserState((next) => (tabs.value = next))
  // pages home again: shown at once (the core made two to four the group again)
  stopPoppedIn = await onBrowserPoppedIn(async () => {
    tabs.value = await browserState().catch(() => tabs.value)
  })
  // the core made the drop itself (the release went past every window): the chip settles
  stopDragEnded = await onBrowserDragEnded((ended) => ended?.from === HOME && settleDrag())
  downloadsList()
    .then((list) => (dlItems.value = list))
    .catch(() => {})
  stopDownloads = await onDownloadsState((list) => (dlItems.value = list))
  try {
    const view = await getSettings()
    // its own window has no App.vue: it puts on the member's theme itself (inside Castle App.vue has)
    if (!props.embedded) wearTheme(view.settings?.theme)
    newTab.value = view.settings?.browserNewTab ?? 'shortcuts'
    companion.value = view.companionLabel || 'Your companion'
    adsOn.value = !!view.settings?.browserBlockAds
  } catch {
    // the default shortcuts
  }
  tabs.value = await browserState()
  // inside Castle the room opens on a new tab when nothing is open yet
  if (props.embedded && !tabs.value.list.length) await browserOpen(null).catch(() => {})
  await readTranslating()
  await readMarks()
  await readWelcome()
  if (current.value && !current.value.url) refreshNewTab()
  schedule()
})
onBeforeUnmount(() => {
  boxes?.disconnect()
  cancelAnimationFrame(frame)
  window.removeEventListener('resize', schedule)
  window.removeEventListener('keydown', onKey)
  if (props.embedded) browserShow([]).catch(() => {})
  stop?.()
  stopDownloads?.()
  stopPoppedIn?.()
  stopDragEnded?.()
  settleDrag()
})
</script>

<template>
  <div ref="rootEl" class="browser" :class="{ embedded }">
    <div class="chips" role="tablist" aria-label="Tabs">
      <span v-if="group" class="chip group" :class="{ on: group.on, news: group.unread > 0, lifted: lifted === 'group' }">
        <button class="name" role="tab" :aria-selected="group.on" :title="`Side by side:\n${group.list}\nDrag past the edge to open in a new window`" @pointerdown="chipDown($event, group.ids, 'group')" @click="tap(pickGroup)" @contextmenu.prevent="openMenu($event, group.ids)">
          <span class="minimap" aria-hidden="true"><i v-for="id in group.ids" :key="id"></i></span>
          {{ chipTitle(group.label) }}
          <span v-if="chipCount(group.unread)" class="unread" :aria-label="`${group.unread} new`">{{ chipCount(group.unread) }}</span>
        </button>
        <button class="mini" :aria-expanded="groupMenu" aria-label="The pages in this tab" title="The pages in this tab" @click="groupMenu = !groupMenu">▾</button>
      </span>
      <span v-for="t in singles" :key="t.id" class="chip" :class="{ on: shownIds.includes(t.id), danger: t.danger, news: t.unread > 0, private: t.private, lifted: lifted === String(t.id) }">
        <button class="name" role="tab" :aria-selected="t.id === tabs.active" :title="t.private ? `Private - ${t.url || t.title}` : t.url || t.title" @pointerdown="chipDown($event, [t.id], t.id)" @click="tap(() => pick(t.id))" @auxclick.middle="close(t.id)" @contextmenu.prevent="openMenu($event, [t.id])">
          <svg v-if="t.private" class="mask" width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M2 9c0-1.1.9-2 2-2h16a2 2 0 0 1 2 2v1.5c0 3-2.4 5.5-5.4 5.5-1.8 0-3-1-3.6-2.4-.6 1.4-1.8 2.4-3.6 2.4C4.4 16 2 13.5 2 10.5zm5 1.2a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2zm10 0a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2z" /></svg>
          {{ chipTitle(t.title) }}
          <span v-if="chipCount(t.unread)" class="unread" :aria-label="`${t.unread} new`">{{ chipCount(t.unread) }}</span>
        </button>
        <button class="mini" :aria-label="`Open ${t.title} on the right`" title="Open on the right" @click="beside(t.id)">⫼</button>
        <button class="mini" :aria-label="`Close ${t.title}`" title="Close" @click="close(t.id)">×</button>
      </span>
      <span v-for="o in outs" :key="o.window" class="chip out" :class="{ private: o.private, danger: o.danger, news: o.unread > 0 && !o.danger }">
        <button class="name" :title="`In its own window - press to bring it forward\n${o.list}`" @click="focusOut(o.window)" @contextmenu.prevent="openMenu($event, o.ids, o.window)">
          <span class="popped" aria-label="In its own window">⧉</span>
          <svg v-if="o.private" class="mask" width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M2 9c0-1.1.9-2 2-2h16a2 2 0 0 1 2 2v1.5c0 3-2.4 5.5-5.4 5.5-1.8 0-3-1-3.6-2.4-.6 1.4-1.8 2.4-3.6 2.4C4.4 16 2 13.5 2 10.5zm5 1.2a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2zm10 0a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2z" /></svg>
          {{ chipTitle(o.title) }}
          <span v-if="chipCount(o.unread)" class="unread" :aria-label="`${o.unread} new`">{{ chipCount(o.unread) }}</span>
        </button>
      </span>
      <button class="chip plus" aria-label="New tab" :title="`New tab (${isMac ? '⌘' : 'Ctrl+'}T)`" @click="add">+</button>
      <button class="chip private-new" :title="`New private tab (${isMac ? '⌘⇧' : 'Ctrl+Shift+'}T) - keeps nothing`" @click="addPrivate"><svg class="mask" width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M2 9c0-1.1.9-2 2-2h16a2 2 0 0 1 2 2v1.5c0 3-2.4 5.5-5.4 5.5-1.8 0-3-1-3.6-2.4-.6 1.4-1.8 2.4-3.6 2.4C4.4 16 2 13.5 2 10.5zm5 1.2a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2zm10 0a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.2z" /></svg> Private</button>
      <button class="chip key" title="Passwords - sealed on this PC" @click="passwordsOpen = !passwordsOpen"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="8" cy="15" r="4" /><path d="M11 12l9-9M17 6l3 3M15 8l2 2" /></svg> Passwords</button>
      <button class="chip key dl" :class="{ busy: dlRingAt !== null }" title="Downloads" @click="dlOpen ? (dlOpen = false) : openDownloads()">
        <span v-if="dlRingAt !== null" class="ring" :style="{ background: `conic-gradient(#7ee0b4 ${dlRingAt * 3.6}deg, rgba(255,255,255,0.15) 0)` }" aria-hidden="true"></span>
        <svg v-else width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 4v11m-4-4 4 4 4-4M5 19h14" /></svg>
        Downloads
      </button>
      <slot name="chips" />
      <button v-if="shownIds.length >= 3" class="phone-view" role="switch" :aria-checked="tabs.phoneView" title="Three or four pages side by side get their phone layout" @click="phoneView">
        Phone view <span class="switch" :class="{ on: tabs.phoneView }" aria-hidden="true"><i></i></span>
      </button>
      <span v-if="hint" class="safe hint" role="status">{{ hint }}</span>
      <span v-else class="safe" title="Web pages here get no Castle permissions: they cannot read your memory, chats or files.">
        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3l8 3v6c0 4.5-3.4 8.4-8 9-4.6-.6-8-4.5-8-9V6z" /></svg>
        Pages here can't reach Castle or your memory
      </span>
    </div>
    <nav class="marks" aria-label="Bookmarks">
      <template v-if="marks.length">
        <button v-for="f in bar.folders" :key="f.name" class="mark folder" :class="{ open: openFolder === f.name }" @click="openFolder = openFolder === f.name ? '' : f.name"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="#f5c864" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /></svg> {{ f.name }}</button>
        <span v-if="bar.folders.length && bar.sites.length" class="rule" aria-hidden="true"></span>
        <button v-for="s in bar.sites" :key="s.url" class="mark" :title="s.url" @click="openMark(s.url)">{{ s.title }}</button>
      </template>
      <template v-else>
        <button v-if="!chromeProfiles.length" class="mark" @click="bringChrome()">★ Bring my Chrome bookmarks</button>
        <template v-else>
          <span class="mark-say">Which Chrome profile?</span>
          <button v-for="p in chromeProfiles" :key="p.folder" class="mark" @click="bringChrome(p.folder)">{{ p.name }}</button>
        </template>
      </template>
    </nav>
    <div v-if="folderShown" class="folder-list" role="menu" :aria-label="folderShown.name">
      <button v-for="i in folderShown.items" :key="i.url" class="mark" role="menuitem" :title="i.url" @click="openMark(i.url)">{{ i.title }}<small v-if="i.sub"> {{ i.sub }}</small></button>
      <button class="mark close" @click="openFolder = ''">Close</button>
    </div>
    <div v-if="groupMenu && group" class="group-list" role="menu" aria-label="The pages in this tab">
      <span class="group-row" v-for="t in group.members" :key="t.id">
        <span class="title">{{ chipTitle(t.title) }}</span>
        <button role="menuitem" @click="takeOut(t.id)">Take out</button>
      </span>
      <button class="close" @click="groupMenu = false">Close</button>
    </div>

    <p v-if="!shownTabs.length && outs.length" class="empty all-out">Your pages are in windows of their own - press a chip to bring one forward, or + for a new tab.</p>
    <div ref="panesEl" class="panes" :style="{ gridTemplateColumns: gridColumns }" @pointermove="drag" @pointerup="release" @pointercancel="release">
      <template v-for="(t, i) in shownTabs" :key="t.id">
        <PaneBar
          :ref="(el) => paneRef(t.id, el)"
          :tab="t"
          :focused="t.id === tabs.active"
          :many="many"
          :translating="translating"
          :companion="companion"
          :ads-on="adsOn"
          @focus="focusPane"
          @close-column="closeColumn"
          @overlay="overlay"
          @page-el="pageEl"
          @problem="problem = $event"
          @translating="translating = $event"
          @marks="readMarks"
          @download-video="openDownloads"
        >
          <template #tools="{ tab }"><slot name="pane-tools" :tab="tab" /></template>
          <template #below="{ tab }"><slot name="pane-below" :tab="tab" /></template>
          <template #page="{ tab }">
            <DangerScreen v-if="tab.danger" :danger="tab.danger" @back="act(() => browserDangerBack(tab.id))" @open="act(() => browserDangerOpen(tab.id))" />
            <main v-else-if="!tab.url && !many" class="new-tab">
              <section v-if="words" class="welcome" aria-live="polite">
                <span class="count">{{ stepNumber(shownStep) }} of {{ STEPS.length }}</span>
                <h2>{{ words.title }}</h2>
                <p>{{ words.body }}</p>
                <div v-if="(shownStep === 'history' || shownStep === 'bookmarks') && welcome.profiles.length > 1" class="profile">
                  Chrome profile
                  <GlassSelect v-model="profile" :options="welcome.profiles.map((p) => ({ value: p.folder, label: p.name }))" aria-label="Chrome profile" />
                </div>
                <div class="choices">
                  <button class="pill" :disabled="welcomeBusy" @click="answer('skip')">Skip</button>
                  <button v-if="words.guide && !guided" class="pill" :disabled="welcomeBusy" @click="askGuide">{{ words.guide }}</button>
                  <button class="pill primary" :disabled="welcomeBusy" @click="answer('yes')">{{ welcomeBusy ? 'Working...' : words.yes }}</button>
                </div>
              </section>
              <p v-if="welcomeSaid" class="said" role="status">{{ welcomeSaid }}</p>
              <span class="label">NEW TAB</span>
              <div v-if="shortcuts.length" class="grid">
                <button v-for="s in shortcuts" :key="s.url" class="shortcut" @click="openShortcut(s.url, tab.id)">
                  <span class="letter" aria-hidden="true">{{ s.letter }}</span>{{ s.name }}
                </button>
              </div>
              <span class="hint">{{ shortcuts.length ? 'Your Artifacts and the dev servers running now' : 'Type an address or something to search for' }}</span>
              <template v-for="list in [{ name: 'MOST VISITED', tiles: library.visited }, { name: 'BOOKMARKS', tiles: library.marks }]" :key="list.name">
                <template v-if="list.tiles.length">
                  <span class="label">{{ list.name }}</span>
                  <div class="grid">
                    <button v-for="s in list.tiles" :key="s.url" class="shortcut" :title="s.url" @click="openShortcut(s.url, tab.id)">
                      <span class="letter" aria-hidden="true">{{ s.letter }}</span>{{ s.name }}
                    </button>
                  </div>
                </template>
              </template>
            </main>
            <p v-else-if="!tab.url" class="empty">{{ tab.private ? 'A private tab keeps nothing: no history, no sign-in, nothing after it closes.' : 'Type an address or a search above.' }}</p>
          </template>
        </PaneBar>
        <div v-if="i < shownTabs.length - 1" class="grip" role="separator" aria-orientation="vertical" title="Drag to change the widths" @pointerdown="grab($event, i)"></div>
      </template>
    </div>
    <template v-if="chipMenu">
      <div class="menu-catch" @pointerdown="closeMenu" @contextmenu.prevent="closeMenu"></div>
      <div class="chip-menu" role="menu" :style="{ left: `${chipMenu.x}px`, top: `${chipMenu.y}px` }">
        <button v-if="!chipMenu.window" role="menuitem" @click="moveOut">Move to a new window</button>
        <template v-else>
          <button role="menuitem" @click="bringBack">Bring it back</button>
          <button role="menuitem" @click="focusOut(chipMenu.window); closeMenu()">Show its window</button>
        </template>
      </div>
    </template>
    <div v-if="edge" class="edge-glow" :class="edge" aria-hidden="true"></div>
    <PasswordsSheet v-if="passwordsOpen" ref="sheetEl" @close="passwordsOpen = false" />
    <DownloadsSheet v-if="dlOpen" ref="sheetEl" :start="dlStart" @close="dlOpen = false" />
    <slot />
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
  </div>
</template>

<style scoped>
/* every chrome colour is the member's theme: its background, accent and text (status colours stay their own) */
/* inside Castle: a dark glass panel in the room, framed by Castle (the pick browser-place-2) */
.browser.embedded {
  position: absolute;
  inset: 10px 14px 14px;
  border-radius: 14px;
  border: 1px solid var(--line);
  overflow: hidden;
  background: color-mix(in srgb, var(--background) 94%, transparent);
  box-shadow: 0 14px 40px rgba(0, 0, 0, 0.45);
}
.browser.embedded .problem {
  position: absolute;
}
.browser {
  position: fixed;
  inset: 0;
  display: flex;
  flex-direction: column;
  background: var(--background);
  color: var(--text);
  font-family: -apple-system, 'Segoe UI', system-ui, sans-serif;
  user-select: none;
}
.bar {
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
}
.strip {
  height: 42px;
  display: flex;
  align-items: flex-end;
  gap: 4px;
  padding: 0 12px;
  background: color-mix(in srgb, var(--background) 96%, transparent);
  overflow: hidden;
}
.tab {
  height: 36px;
  width: 220px;
  min-width: 90px;
  flex-shrink: 1;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 6px 0 12px;
  border-radius: 8px 8px 0 0;
  color: var(--text-dim);
  font-size: 13px;
  cursor: pointer;
}
/* the pages side by side as one stacked chip, to the pick browser-split-2 */
.tab.group {
  border: 1px solid var(--accent);
  box-shadow:
    3px -3px 0 -1px color-mix(in srgb, var(--accent) 35%, transparent),
    0 0 10px color-mix(in srgb, var(--accent) 30%, transparent);
}
.minimap {
  display: inline-flex;
  gap: 2px;
}
.minimap i {
  width: 5px;
  height: 14px;
  border-radius: 2px;
  border: 1px solid var(--accent);
}
.x.beside {
  opacity: 0;
}
.tab:hover .x.beside {
  opacity: 1;
}
.phone-view {
  margin-left: auto;
  align-self: center;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 4px 10px;
  border-radius: 10px;
  border: 1px solid var(--line);
  background: color-mix(in srgb, var(--background) 85%, transparent);
  color: var(--text);
  font-size: 12px;
  cursor: pointer;
}
.switch {
  width: 30px;
  height: 16px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--accent) 25%, transparent);
  display: inline-flex;
  align-items: center;
  padding: 2px;
  box-sizing: border-box;
}
.switch i {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: #fff;
  transition: transform 0.15s;
}
.switch.on {
  background: #3fcf9a;
}
.switch.on i {
  transform: translateX(14px);
}
.columns {
  flex: 1;
  min-height: 0;
  display: flex;
}
.column {
  min-width: 0;
  display: flex;
}
.column-new {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  border-left: 1px solid color-mix(in srgb, var(--accent) 12%, transparent);
  cursor: pointer;
}
/* a site with news: a mint count and a soft gold glow, the twin of CHAT's */
.tab.news {
  box-shadow:
    inset 0 0 0 1px rgba(230, 194, 122, 0.9),
    0 0 10px rgba(230, 194, 122, 0.45);
}
.news-count {
  flex-shrink: 0;
  padding: 0 6px;
  border-radius: 999px;
  background: #7ee0b8;
  color: #0b2a20;
  font-size: 11px;
  font-weight: 700;
  line-height: 16px;
}
/* a tab the guard held back glows red until it leaves the page */
.tab.held {
  color: #ffd6d9;
  background: rgba(200, 10, 20, 0.35);
  box-shadow:
    inset 0 0 0 1px #ff3a46,
    0 0 12px rgba(255, 40, 50, 0.6);
}
.tab:hover {
  background: color-mix(in srgb, var(--accent) 8%, transparent);
}
.tab.on {
  background: color-mix(in srgb, var(--background) 92%, transparent);
  color: var(--text);
  box-shadow: inset 0 2px 0 var(--accent);
}
.dot {
  width: 8px;
  height: 8px;
  border-radius: 4px;
  flex-shrink: 0;
  background: var(--accent);
}
.dot.local {
  background: var(--good);
}
.dot.blank {
  background: var(--text-dim);
}
.name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.x {
  width: 22px;
  height: 22px;
  display: grid;
  place-items: center;
  border: 0;
  border-radius: 4px;
  background: transparent;
  color: var(--text-dim);
  cursor: pointer;
}
.x:hover {
  background: var(--hover);
  color: var(--text);
}
.safe {
  margin-left: auto;
  align-self: center;
  display: flex;
  align-items: center;
  gap: 6px;
  padding-left: 12px;
  font-size: 12px;
  color: var(--text-dim);
  white-space: nowrap;
}
.safe svg {
  color: var(--good);
}
.safe.warning {
  max-width: 60%;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-weight: 600;
}
.safe.warning.dangerous {
  color: #ff7a6b;
}
.safe.warning.suspicious {
  color: var(--warn, #e0b060);
}
.safe.hint {
  color: var(--warn);
}
.tools {
  height: 52px;
  box-sizing: border-box;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 12px;
  background: color-mix(in srgb, var(--background) 92%, transparent);
  border-bottom: 1px solid color-mix(in srgb, var(--accent) 18%, transparent);
}
.icon {
  width: 36px;
  height: 36px;
  flex-shrink: 0;
  display: grid;
  place-items: center;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  cursor: pointer;
}
.icon.add {
  width: 32px;
  height: 32px;
  margin-bottom: 2px;
  color: var(--text-dim);
}
.icon:hover:not(:disabled) {
  background: var(--hover);
}
.icon:disabled,
.pill:disabled {
  opacity: 0.4;
  cursor: default;
}
.address {
  flex: 1;
  min-width: 120px;
  height: 36px;
  box-sizing: border-box;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 0 14px;
  border-radius: 18px;
  background: color-mix(in srgb, var(--background) 85%, transparent);
  border: 1px solid var(--line);
}
.address {
  position: relative;
}
.suggest-under {
  top: 42px;
  left: 0;
  right: 0;
}
.address:focus-within {
  border-color: var(--accent);
}
.address input {
  flex: 1;
  min-width: 0;
  border: 0;
  outline: none;
  background: transparent;
  color: var(--text);
  font: inherit;
  font-size: 14px;
  user-select: text;
}
.hidden {
  position: absolute;
  left: -9999px;
}
.pill {
  height: 36px;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 14px;
  border-radius: 18px;
  border: 1px solid var(--line);
  background: color-mix(in srgb, var(--accent) 8%, transparent);
  color: var(--text);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
  white-space: nowrap;
}
.pill:hover:not(:disabled) {
  background: color-mix(in srgb, var(--accent) 18%, transparent);
}
.new-tab {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 28px;
  padding: 24px;
}
.label {
  font-size: 13px;
  letter-spacing: 0.22em;
  color: var(--text-dim);
}
.welcome {
  position: relative;
  width: min(560px, 100%);
  padding: 18px 20px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background: color-mix(in srgb, var(--accent) 6%, transparent);
}
.welcome h2 {
  margin: 0 0 8px;
  font-size: 17px;
}
.welcome p {
  margin: 0 0 14px;
  color: var(--text-dim);
  font-size: 13.5px;
  line-height: 1.5;
}
.welcome .count {
  position: absolute;
  top: 14px;
  right: 16px;
  font-size: 12px;
  color: var(--text-dim);
}
.welcome .profile {
  display: flex;
  gap: 8px;
  align-items: center;
  margin-bottom: 12px;
  font-size: 13px;
}
.choices {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  justify-content: flex-end;
}
.icon.starred {
  color: var(--warn);
}
/* the page is its own webview just below the bar: the choice stays inside the bar, never under it */
.fill {
  display: flex;
  gap: 6px;
  align-items: center;
}
.logins {
  display: flex;
  gap: 4px;
  max-width: 320px;
  overflow-x: auto;
}
.logins button {
  height: 30px;
  padding: 0 10px;
  border: 1px solid var(--line);
  border-radius: 15px;
  background: none;
  color: var(--text);
  font: inherit;
  font-size: 12.5px;
  white-space: nowrap;
  cursor: pointer;
}
.logins button:hover {
  background: var(--hover);
}
.pill.primary {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 22%, transparent);
}
.said {
  margin: 0;
  color: var(--good);
  font-size: 13px;
}
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
  gap: 16px;
  width: min(640px, 100%);
}
.shortcut {
  height: 96px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  border-radius: 12px;
  border: 1px solid var(--line);
  background: color-mix(in srgb, var(--background) 62%, transparent);
  color: var(--text);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
}
.shortcut:hover {
  background: color-mix(in srgb, var(--accent) 18%, transparent);
}
.letter {
  width: 32px;
  height: 32px;
  display: grid;
  place-items: center;
  border-radius: 8px;
  background: color-mix(in srgb, var(--accent) 22%, transparent);
  color: var(--accent);
  font-weight: 700;
}
.hint {
  font-size: 12px;
  color: var(--text-dim);
}
.problem {
  position: fixed;
  left: 16px;
  bottom: 12px;
  margin: 0;
  padding: 8px 12px;
  border-radius: 8px;
  background: color-mix(in srgb, var(--background) 92%, transparent);
  border: 1px solid var(--bad);
  color: var(--bad);
  font-size: 12px;
}
@media (max-width: 860px) {
  .safe {
    display: none;
  }
}

/* ---------- the Keep's look: chips, the group's list, panes with their own toolbars ---------- */
.chips {
  flex-shrink: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 10px 12px 8px;
}
.chip {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 0 4px 0 2px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: color-mix(in srgb, var(--background) 45%, transparent);
  font-size: 13px;
  color: var(--text);
}
.chip.on {
  border-color: color-mix(in srgb, var(--accent) 90%, transparent);
  background: color-mix(in srgb, var(--accent) 14%, transparent);
}
.chip .name {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  max-width: 230px;
  padding: 6px 8px;
  border: 0;
  background: transparent;
  color: inherit;
  font: inherit;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  cursor: pointer;
}
.chip .mini {
  padding: 4px 6px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--text-dim);
  font-size: 14px;
  cursor: pointer;
}
.chip .mini:hover {
  background: color-mix(in srgb, var(--accent) 15%, transparent);
  color: var(--text);
}
.chip.plus {
  padding: 5px 12px;
  cursor: pointer;
  font-size: 15px;
}
.chip .unread {
  min-width: 16px;
  padding: 0 5px;
  border-radius: 999px;
  background: #7ee0b8;
  color: #0b2a20;
  font-size: 11px;
  font-weight: 700;
  line-height: 16px;
  text-align: center;
}
.chip.news {
  box-shadow:
    inset 0 0 0 1px rgba(230, 194, 122, 0.9),
    0 0 10px rgba(230, 194, 122, 0.45);
}
.chip.danger {
  border-color: #ff3a46;
  background: rgba(200, 10, 20, 0.35);
  box-shadow: 0 0 12px rgba(255, 40, 50, 0.6);
}
.chip.private {
  border-color: rgba(168, 120, 255, 0.7);
}
.chip.private-new {
  gap: 6px;
  padding: 6px 12px;
  border-color: rgba(168, 120, 255, 0.7);
  background: rgba(120, 80, 220, 0.3);
  cursor: pointer;
}
.marks,
.folder-list {
  flex-shrink: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  padding: 0 12px 8px;
}
.folder-list {
  max-height: 40vh;
  overflow-y: auto;
}
.mark {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  max-width: 220px;
  padding: 4px 10px;
  border-radius: 9px;
  border: 1px solid var(--line);
  background: color-mix(in srgb, var(--background) 45%, transparent);
  color: var(--text);
  font-size: 12.5px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  cursor: pointer;
}
.mark small {
  color: var(--text-dim);
}
.mark.open {
  border-color: #f5c864;
}
.mark-say {
  font-size: 12.5px;
  color: var(--text-dim);
}
.rule {
  width: 1px;
  height: 18px;
  background: var(--line);
}
.chip.key {
  gap: 6px;
  padding: 6px 12px;
  color: #8ff0cb;
  cursor: pointer;
}
.chip.dl .ring {
  display: inline-block;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  -webkit-mask: radial-gradient(circle, transparent 4px, #000 4.5px);
  mask: radial-gradient(circle, transparent 4px, #000 4.5px);
}
.chip.dl.busy {
  border-color: rgba(126, 224, 180, 0.6);
}
.mask {
  flex-shrink: 0;
  color: #c9b4ff;
}
.chip.group .name {
  gap: 8px;
}
.group-list {
  flex-shrink: 0;
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 0 12px 8px;
}
.group-row {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 4px 6px 4px 12px;
  border: 1px solid color-mix(in srgb, var(--accent) 50%, transparent);
  border-radius: 999px;
  font-size: 12.5px;
}
.group-row button,
.group-list .close {
  padding: 3px 10px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: color-mix(in srgb, var(--background) 85%, transparent);
  color: var(--text);
  font-size: 12px;
  cursor: pointer;
}
.panes {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-rows: 100%;
  padding: 0 10px 10px;
}
.grip {
  cursor: col-resize;
  background: linear-gradient(90deg, transparent 4px, color-mix(in srgb, var(--accent) 35%, transparent) 4px, color-mix(in srgb, var(--accent) 35%, transparent) 6px, transparent 6px);
}
.grip:hover {
  background: linear-gradient(90deg, transparent 3px, color-mix(in srgb, var(--accent) 90%, transparent) 3px, color-mix(in srgb, var(--accent) 90%, transparent) 7px, transparent 7px);
}
.empty {
  margin: auto;
  color: var(--text-dim);
  font-size: 13px;
  text-align: center;
  padding: 0 16px;
}
.new-tab {
  overflow-y: auto;
}

/* ---------- a chip dragged out, and the chips of tabs in windows of their own ---------- */
.chip .name {
  touch-action: none;
}
/* the dragged chip's spot: a dashed outline, its words hidden */
.chip.lifted {
  border: 1.5px dashed color-mix(in srgb, var(--accent) 85%, transparent);
  background: transparent;
  box-shadow: none;
}
.chip.lifted > * {
  visibility: hidden;
}
/* a tab in a window of its own: dimmer, its frame dashed, the ⧉ mark */
.chip.out {
  opacity: 0.62;
  border-style: dashed;
}
.chip.out:hover {
  opacity: 0.9;
}
.chip .popped {
  color: var(--accent);
  font-size: 14px;
}
.all-out {
  flex: 0;
  margin: 30px auto;
}
.menu-catch {
  position: fixed;
  inset: 0;
  z-index: 39;
}
.chip-menu {
  position: fixed;
  z-index: 40;
  display: flex;
  flex-direction: column;
  min-width: 190px;
  padding: 4px;
  border: 1px solid color-mix(in srgb, var(--accent) 45%, transparent);
  border-radius: 10px;
  background: color-mix(in srgb, var(--background) 94%, transparent);
  box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5);
  backdrop-filter: blur(var(--glass-blur));
}
.chip-menu button {
  padding: 7px 12px;
  border: 0;
  border-radius: 7px;
  background: none;
  color: var(--text);
  font: inherit;
  font-size: 13px;
  text-align: left;
  white-space: nowrap;
  cursor: pointer;
}
.chip-menu button:hover {
  background: color-mix(in srgb, var(--accent) 18%, transparent);
}
/* the room's edge nearest the dragged chip glows in the accent */
.edge-glow {
  position: absolute;
  z-index: 50;
  pointer-events: none;
  background: color-mix(in srgb, var(--accent) 85%, transparent);
  box-shadow:
    0 0 18px 6px color-mix(in srgb, var(--accent) 70%, transparent),
    0 0 46px 12px color-mix(in srgb, var(--accent) 40%, transparent);
}
.edge-glow.right {
  top: 0;
  right: 0;
  bottom: 0;
  width: 3px;
}
.edge-glow.left {
  top: 0;
  bottom: 0;
  left: 0;
  width: 3px;
}
.edge-glow.top {
  top: 0;
  right: 0;
  left: 0;
  height: 3px;
}
.edge-glow.bottom {
  right: 0;
  bottom: 0;
  left: 0;
  height: 3px;
}
</style>
