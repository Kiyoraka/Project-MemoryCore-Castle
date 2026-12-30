<script setup>
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { Terminal } from '@xterm/xterm'
import { FitAddon } from '@xterm/addon-fit'
import { Unicode11Addon } from '@xterm/addon-unicode11'
import '@xterm/xterm/css/xterm.css'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import ChatView from './ChatView.vue'
import ProfileView from '../views/profile/ProfileView.vue'
import BrainChat from './brain/BrainChat.vue'
import BrainLog from './brain/BrainLog.vue'
import BrainView from './brain/BrainView.vue'
import { dropGoes } from './brain/dropGoes.js'
import { useBrain } from './brain/useBrain.js'
import { lastRows } from './screenrows.js'
import { logScroll } from './logscroll.js'
import { isTerminalReply } from './terminalreply.js'
import { openLink } from './links.js'
import { isMac, modKey } from '../platform.js'
import QuickActions from './QuickActions.vue'
import ToLatestButton from './ToLatestButton.vue'
import {
  clipboardCopy,
  clipboardPaste,
  devChatShown,
  devResize,
  devSnapshot,
  devState,
  devWake,
  devWrite,
  freshStart,
  freshPhoneNotice,
  onDevExit,
  onDevOutput,
  onSessionFull,
  onStoryExit,
  onStoryOutput,
  onTerminalExit,
  onTerminalOutput,
  onWorldsmithExit,
  onWorldsmithOutput,
  onScriptoriumExit,
  onScriptoriumOutput,
  onMusicExit,
  onMusicOutput,
  onWakeRequest,
  commandSessionResize,
  commandSessionSnapshot,
  commandSessionState,
  commandSessionWake,
  commandSessionWrite,
  onCommandExit,
  onCommandOutput,
  takeAutoWake,
  terminalResize,
  terminalStart,
  terminalState,
  terminalWrite,
} from '../api/castle.js'
import { devRoom, sessionView, tabForSlot } from '../views/dev/devtabs.js'
import { nodeRoom } from '../views/command/command.js'
import { fullLineFor, noticeKey, noticeWords } from './modelnotice.js'
import { logColours } from './logcolours.js'
import { cardWords, nextCard, notNow, restingFresh, showsCard, tellsPhone } from './freshstart.js'

const props = defineProps({
  // Changes whenever Settings saves, so the session status is read again.
  settingsStamp: { type: Number, default: 0 },
  // undefined for the companion's main session, 'story' for the STORY room's
  room: { type: String, default: undefined },
  // the companion's name, for the buttons and messages
  companion: { type: String, default: 'Your companion' },
  // a room may keep a drop for itself (MUSIC STUDIO's SEED): false from it leaves the drop out of the chat
  dropFilter: { type: Function, default: null },
  // 'claude' or 'codex'
  cli: { type: String, default: 'claude' },
  // A DEV tab's slot (0-7): the panel then serves that tab's session, sits inside the tab (no
  // header, quick actions or drag handle) and its CHAT / LOG is chosen by `showLog`.
  devSlot: { type: Number, default: null },
  // A conversation on another computer (COMMAND): { node, session }. The panel then serves that
  // conversation over the node's stream, sits inside its card like a DEV tab, and `showLog` chooses.
  node: { type: Object, default: null },
  // (DEV) the tab is the one showing: its chat is read only then
  shown: { type: Boolean, default: true },
  // (DEV) the Log shows instead of the chat
  showLog: { type: Boolean, default: false },
})
// (DEV) `view`: 'chat' | 'log' when the panel switched itself; `running`: the session started or
// ended; `state`: a fresh dev state from Wake; `busy`: the companion is working (Chat's typing
// bubble); `replied`: an answer is there (the companion's, or a brain's); `context`: the session's context ({ percent, tokens }) when it changes, null once it ends
const emit = defineEmits(['settings', 'setup', 'view', 'running', 'state', 'busy', 'replied', 'context'])

const isDev = props.devSlot !== null && props.devSlot !== undefined
const isNode = !isDev && !!props.node?.node && !!props.node?.session
// a DEV tab or a node's conversation: no header, quick actions or drag handle; CHAT / LOG chosen outside
const embedded = isDev || isNode
// the companion's own main session: no room (STORY and WORLDSMITH have their own) and no DEV tab
const isMain = !embedded && !props.room
// HOME's panel has a PROFILE tab (the emotion engine); STORY, WORLDSMITH and DEV tabs do not
const hasProfile = isMain
// BRAIN (HOME alone): who answers in the chat while the main companion rests. A client's own Castle has none.
const brain = isMain ? useBrain() : null
const hasBrain = () => !!brain?.state.value
// the brain that answers now ('' or none: the main companion); the terminal and its chat stay mounted underneath
const dreaming = () => (hasBrain() && brain.card.value ? brain.card.value : null)
// (LOG) the member asked for the terminal itself while a brain answers
const terminalLog = ref(false)
// the main companion's plan says its limit is reached: another brain is offered, never put in by itself
const atLimit = ref(false)
// the room Chat reads: a DEV tab's is routed to its own session (see castle.js)
const chatRoom = isDev ? devRoom(props.devSlot) : isNode ? nodeRoom(props.node.node, props.node.session) : props.room

// The one session this panel serves: the companion's (main or STORY) or a DEV tab's.
const session = isDev
  ? {
      async state() {
        return sessionView(tabForSlot((await devState()).tabs, props.devSlot))
      },
      snapshot: () => devSnapshot(props.devSlot),
      async start(cols, rows) {
        const state = await devWake(props.devSlot, cols, rows)
        emit('state', state)
        return sessionView(tabForSlot(state.tabs, props.devSlot))
      },
      write: (data) => devWrite(props.devSlot, data),
      resize: (cols, rows) => devResize(props.devSlot, cols, rows),
      onOutput: (handler) => onDevOutput(props.devSlot, handler),
      onExit: (handler) => onDevExit(props.devSlot, handler),
    }
  : isNode
  ? {
      state: () => commandSessionState(props.node.node, props.node.session),
      snapshot: () => commandSessionSnapshot(props.node.node, props.node.session),
      start: (cols, rows) => commandSessionWake(props.node.node, props.node.session, cols, rows),
      write: (data) => commandSessionWrite(props.node.node, props.node.session, data),
      resize: (cols, rows) => commandSessionResize(props.node.node, props.node.session, cols, rows),
      onOutput: (handler) => onCommandOutput(props.node.node, props.node.session, handler),
      onExit: (handler) => onCommandExit(props.node.node, props.node.session, handler),
    }
  : {
      state: () => terminalState(props.room),
      snapshot: null,
      start: (cols, rows, greet, fresh) => terminalStart(cols, rows, props.room, greet, fresh),
      write: (data) => terminalWrite(data, props.room),
      resize: (cols, rows) => terminalResize(cols, rows, props.room),
      onOutput: props.room === 'story' ? onStoryOutput : props.room === 'worldsmith' ? onWorldsmithOutput : props.room === 'scriptorium' ? onScriptoriumOutput : props.room === 'music' ? onMusicOutput : onTerminalOutput,
      onExit: props.room === 'story' ? onStoryExit : props.room === 'worldsmith' ? onWorldsmithExit : props.room === 'scriptorium' ? onScriptoriumExit : props.room === 'music' ? onMusicExit : onTerminalExit,
    }

const WIDTH_KEY = 'castle.panelWidth'
const VIEW_KEY = 'castle.panelView'
const MIN_WIDTH = 25
const MAX_WIDTH = 75

const surface = ref(null)
const panel = ref(null)
const running = ref(false)
// the companion is working on a reply (from Chat), for the header's dot
const busy = ref(false)
let starting = false
const activeProvider = ref(null)
const ended = ref(false)
const status = ref({ ready: false, message: '', fix: null })
// the resting screen offers "Start fresh" beside Wake (the main session only)
const offersFresh = ref(false)
// a fresh start ended the old session and its new one never got going: Start fresh tries it again
const freshRetry = ref(false)
// the session started on another model because its own weekly share is spent (one line, closable)
const notice = ref(null)
const closedNotice = ref('')
const problem = ref('')
const width = ref(readWidth())
// CHAT or LOG under the companion's portrait; the wide button gives the panel the whole screen.
const view = ref(readView())
const expanded = ref(false)
const chat = ref(null)
const brainChat = ref(null)
// A file is being dragged over Castle while this panel shows.
const dropping = ref(false)

const quoted = (path) => (/\s/.test(path) ? `"${path}"` : path)

// Files dropped on Castle land where the member is: in Chat's box (pictures previewed), or typed into
// the Log. Only while this panel is the one showing.
function onDragDrop(event) {
  if (!panel.value || panel.value.offsetParent === null) return
  const drop = event.payload
  if (drop.type === 'enter' || drop.type === 'over') dropping.value = true
  else if (drop.type === 'leave') dropping.value = false
  else if (drop.type === 'drop') {
    dropping.value = false
    const paths = drop.paths ?? []
    if (!paths.length) return
    if (props.dropFilter && props.dropFilter(drop) === false) return
    const to = dropGoes({ brain: !!dreaming(), view: view.value, terminal: terminalLog.value })
    if (to === 'chat') chat.value?.addPaths(paths)
    else if (to === 'brain') brainChat.value?.refuseFiles()
    else if (to === 'log' && running.value) term.paste(paths.map(quoted).join(' '))
  }
}

function readView() {
  if (embedded) return props.showLog ? 'log' : 'chat'
  try {
    const saved = localStorage.getItem(VIEW_KEY)
    if (saved === 'chat' || saved === 'log' || ((saved === 'profile' || saved === 'brain') && hasProfile)) return saved
  } catch {
    // Storage can be unavailable; Chat is shown.
  }
  return 'chat'
}

function setView(next) {
  view.value = next
  if (embedded) {
    // the DEV tab's own Log button follows
    emit('view', next)
    return
  }
  try {
    localStorage.setItem(VIEW_KEY, next)
  } catch {
    // Not kept; the next start shows Log.
  }
}

let term
let fit
let observer
let fitTimer
const stopListening = []

// Scrolled up in the Log, the member gets an arrow back to the newest line, with a dot when lines
// arrived meanwhile.
const logAt = ref({ away: false, unseen: false, base: 0 })
function checkLogScroll() {
  logAt.value = logScroll(logAt.value, term.buffer.active)
}
function logToLatest() {
  term.scrollToBottom()
  checkLogScroll()
  term.focus()
}

function readWidth() {
  try {
    const saved = Number(localStorage.getItem(WIDTH_KEY))
    if (saved >= MIN_WIDTH && saved <= MAX_WIDTH) return saved
  } catch {
    // Storage can be unavailable; the theme's width is used.
  }
  return null
}

// read from the panel, not the page: a theme may give its panels colours of their own
function panelColours() {
  const style = getComputedStyle(surface.value)
  return logColours({ text: style.getPropertyValue('--text').trim(), accent: style.getPropertyValue('--accent').trim() })
}
let recolour // while the panel lives: another theme gives the Log its colours at once

function show(state) {
  activeProvider.value = state.provider ?? null
  running.value = state.running
  status.value = state.status
  offersFresh.value = state.offersFreshStart === true
  freshRetry.value = state.freshRetry === true
  notice.value = state.notice ?? null
}

const noticeLine = () => (noticeKey(notice.value) === closedNotice.value ? '' : noticeWords(notice.value, props.companion))

function fitNow() {
  if (!fit || !surface.value || surface.value.clientWidth === 0) return
  fit.fit()
  if (running.value) session.resize(term.cols, term.rows).catch(() => {})
}

function scheduleFit() {
  clearTimeout(fitTimer)
  fitTimer = setTimeout(fitNow, 60)
}

// The clipboard goes through Windows itself (the core), never the browser's: a paste brings
// text, copied files as their paths, or a picture saved as a PNG whose path is pasted.
async function pasteIntoSession() {
  if (!running.value) return
  try {
    const pasted = await clipboardPaste()
    if (pasted.kind !== 'empty') term.paste(pasted.text)
  } catch {
    // Nothing pasted; the clipboard could not be read.
  }
}

function copySelection() {
  const text = term.getSelection()
  if (text) clipboardCopy(text).catch(() => {})
  term.clearSelection()
}

// Ctrl+V, Ctrl+Shift+V and Shift+Insert paste; Ctrl+C copies a selection and otherwise goes to
// the session as usual (interrupt). preventDefault stops the browser's own paste, so nothing doubles.
// On a Mac the same is ⌘V and ⌘C (Ctrl+C there always interrupts, as in Terminal).
function clipboardKeys(event) {
  if (event.type !== 'keydown') return true
  const key = event.key.toLowerCase()
  if ((modKey(event) && key === 'v') || (event.shiftKey && event.key === 'Insert')) {
    event.preventDefault()
    pasteIntoSession()
    return false
  }
  if (modKey(event) && key === 'c' && term.hasSelection()) {
    event.preventDefault()
    copySelection()
    return false
  }
  if (isMac && event.metaKey && key === 'c') return false // ⌘C with nothing selected: nothing to copy, nothing sent
  return true
}

// Right-click, as in Windows Terminal: copy when text is selected, paste when not.
function onRightClick(event) {
  event.preventDefault()
  if (term.hasSelection()) copySelection()
  else pasteIntoSession()
}

// `greet`: true only when the member pressed Wake, so Castle opens the conversation. A wake Castle
// does itself (at launch, or on a request from elsewhere) starts a blank session as before.
// `fresh`: "Start fresh" - a new talk instead of picking the last one up.
async function wake({ greet = false, fresh = false } = {}) {
  if (running.value) {
    term.focus()
    return
  }
  problem.value = ''
  fitNow()
  // The console asks this screen where its cursor is the moment it starts, before Castle has said
  // the session is running; the answer must still reach it or the CLI never begins.
  starting = true
  try {
    show(await session.start(term.cols, term.rows, greet === true, fresh === true))
    ended.value = false
    term.focus()
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    starting = false
  }
}

function startDrag(event) {
  const box = panel.value.parentElement.getBoundingClientRect()
  const move = (e) => {
    const percent = ((e.clientX - box.left) / box.width) * 100
    width.value = Math.round(Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, percent)))
  }
  const stop = () => {
    window.removeEventListener('pointermove', move)
    window.removeEventListener('pointerup', stop)
    try {
      localStorage.setItem(WIDTH_KEY, String(width.value))
    } catch {
      // Not kept; the width resets next time.
    }
  }
  window.addEventListener('pointermove', move)
  window.addEventListener('pointerup', stop)
  event.preventDefault()
}

onMounted(async () => {
  term = new Terminal({
    allowTransparency: true,
    allowProposedApi: true,
    cursorBlink: true,
    ...(isMac ? { macOptionIsMeta: true } : {}),
    fontFamily: "'Cascadia Mono', Consolas, ui-monospace, Menlo, 'SF Mono', monospace",
    fontSize: 14,
    lineHeight: 1.15,
    scrollback: 10000,
    // a link the CLI prints as a terminal link (Claude Code's sign-in page on a new node, for one) opens where
    // Settings > Rooms > Browser says, like a chat's link; links.js and the core still refuse all but https and this computer
    linkHandler: { activate: (event, uri) => openLink(uri, { x: event.clientX, y: event.clientY }) },
    ...panelColours(),
  })
  recolour = new MutationObserver(() => Object.assign(term.options, panelColours()))
  recolour.observe(document.documentElement, { attributeFilter: ['style'] })
  const home = surface.value.closest('.home')
  if (home) recolour.observe(home, { attributeFilter: ['data-stage'] })
  fit = new FitAddon()
  term.loadAddon(fit)
  term.loadAddon(new Unicode11Addon())
  term.unicode.activeVersion = '11'
  term.open(surface.value)
  term.onScroll(checkLogScroll)
  term.onWriteParsed(checkLogScroll)
  // the member's own wheel or scrollbar, which onScroll does not tell
  surface.value.querySelector('.xterm-viewport')?.addEventListener('scroll', checkLogScroll, { passive: true })
  term.attachCustomKeyEventHandler(clipboardKeys)
  surface.value.addEventListener('contextmenu', onRightClick)
  term.onData((data) => {
    if (running.value || starting || isTerminalReply(data)) session.write(data).catch(() => {})
  })

  // Listen before anything starts: the console asks this screen a question before it runs.
  // A session started from behind the scenes (a phone message waking it) speaks without this screen
  // having asked: when words arrive while it thinks the companion is asleep, ask once what is true.
  let checking = false
  stopListening.push(
    await session.onOutput((text) => {
      term.write(text)
      if (running.value || checking) return
      checking = true
      recheck().finally(() => setTimeout(() => (checking = false), 1500))
    }),
  )
  stopListening.push(
    await session.onExit(async () => {
      running.value = false
      ended.value = true
      try {
        show(await session.state())
      } catch {
        // the last status stays
      }
    }),
  )

  fitNow()
  observer = new ResizeObserver(scheduleFit)
  observer.observe(surface.value)

  // the tray's Wake and the start-up wake are the companion's main session's only
  if (isMain) stopListening.push(await onWakeRequest(wake))
  try {
    stopListening.push(await getCurrentWebview().onDragDropEvent(onDragDrop))
  } catch {
    // No drop events outside Castle's window (a browser preview).
  }

  const state = await session.state()
  show(state)
  const snapshot = state.snapshot ?? (session.snapshot && state.running ? await session.snapshot().catch(() => '') : '')
  if (snapshot) term.write(snapshot)

  // Once per sign-in, and only now that this screen is listening (the main session only).
  if (isMain && !state.running && (await takeAutoWake())) {
    if (state.status.ready) await wake()
    else problem.value = `${props.companion} could not start by itself: ${state.status.message}`
  }
})

// The memory folder may have changed in Settings, or while Castle was hidden: read it again.
async function recheck() {
  try {
    show(await session.state())
    problem.value = ''
  } catch {
    // The last status stays.
  }
}
watch(() => props.settingsStamp, recheck)
window.addEventListener('castle-provider-changed', recheck)
onBeforeUnmount(() => window.removeEventListener('castle-provider-changed', recheck))
const whenShown = () => {
  if (document.visibilityState === 'visible' && !running.value) recheck()
}
document.addEventListener('visibilitychange', whenShown)
onBeforeUnmount(() => document.removeEventListener('visibilitychange', whenShown))

// Switching CHAT and LOG, or going wide, keeps the session; the Log is refitted and, when it is
// the one showing, the cursor goes back into it.
watch([view, expanded], () => {
  scheduleFit()
  if (running.value && view.value === 'log') setTimeout(() => term.focus(), 80)
})

onBeforeUnmount(() => {
  observer?.disconnect()
  recolour?.disconnect()
  stopListening.forEach((stop) => stop())
  term?.dispose()
})

// DEV: the tab's Log button chooses CHAT or LOG; its chat is read only while the tab shows (set at
// once, before Chat's own read when it comes into view); the tab hears when the session starts or ends.
if (isDev) {
  watch(() => props.showLog, (on) => {
    if ((view.value === 'log') !== on) view.value = on ? 'log' : 'chat'
  })
  watch(() => props.shown, (on) => devChatShown(props.devSlot, on), { immediate: true, flush: 'sync' })
  watch(() => props.shown, (on) => on && scheduleFit())
  watch(running, (on) => emit('running', on))
  onBeforeUnmount(() => devChatShown(props.devSlot, false))
}

// COMMAND: the card's Log button chooses CHAT or LOG the same way; the card hears start and end.
if (isNode) {
  watch(() => props.showLog, (on) => {
    if ((view.value === 'log') !== on) view.value = on ? 'log' : 'chat'
  })
  watch(() => props.shown, (on) => on && scheduleFit())
  watch(running, (on) => emit('running', on))
}

// A session that keeps filling up: the watch's one line for this panel (unstick.rs), cleared by an
// empty line or the close button. STORY and WORLDSMITH have no such line.
const fullLine = ref('')
if (isMain || isDev) {
  onSessionFull((payload) => {
    if (fullLineFor(payload, isDev ? props.devSlot : null) !== null) fullLine.value = payload.line
  }).then((stop) => stopListening.push(stop))
}

// The home chat is never compacted: near full, her card asks to start fresh (fresh_start.rs). The
// main session only, Claude Code's meter only; a draft in Chat's box is untouched by it.
const contextPercent = ref(null)
const freshState = ref('watching')
if (isMain) {
  watch([contextPercent, busy, running], () => {
    const before = freshState.value
    freshState.value = nextCard(before, { percent: contextPercent.value, busy: busy.value, running: running.value })
    // on the phone the card is never seen: the companion says it there (Remote Control in HOME)
    if (tellsPhone(before, freshState.value)) freshPhoneNotice(Math.round(contextPercent.value)).catch(() => {})
  })
}
async function startFresh() {
  freshState.value = 'running'
  try {
    await freshStart()
  } catch {
    // the panel's line says why (fresh_start.rs tells it)
  } finally {
    contextPercent.value = null
    freshState.value = 'watching'
  }
}

// What Chat sends goes into the same session, exactly as if typed in the Log.
function writeToSession(data) {
  if (!running.value) return Promise.resolve()
  return session.write(data)
}

// Chat's answer buttons read the menu on the Log's screen. `typed`: dim text left out (Claude Code's
// placeholder in an empty prompt is dim), for Chat's mic reading the words in the prompt.
function screenLines(count = 25, { typed = false } = {}) {
  if (!term) return []
  const buffer = term.buffer.active
  const end = buffer.baseY + term.rows
  const rowAt = (y) => {
    const line = buffer.getLine(y)
    return line ? (typed ? typedText(line) : line.translateToString(true)) : ''
  }
  return lastRows(rowAt, buffer.baseY, end, count)
}

function typedText(line) {
  let text = ''
  for (let x = 0; x < line.length; x += 1) {
    const cell = line.getCell(x)
    // the second half of a wide character has no width of its own
    if (!cell || cell.getWidth() === 0) continue
    text += cell.isDim() ? ' ' : cell.getChars() || ' '
  }
  return text.trimEnd()
}

// a file put in the chat from outside (the DEV tab's FILES reader), as if dropped in the box
const addPaths = (paths) => chat.value?.addPaths(paths)
/** Words into the chat that answers now: a brain's own while one does. */
async function addText(text) {
  if (!dreaming()) return chat.value?.addText(text)
  setView('chat')
  await nextTick()
  brainChat.value?.addText(text)
}
defineExpose({ wake, screenLines, writeToSession, addPaths, addText })
</script>

<template>
  <section
    ref="panel"
    class="terminal-panel"
    :class="{ wide: expanded, embedded }"
    :style="!embedded && !expanded && width ? { width: width + '%' } : null"
    :aria-label="companion"
  >
    <div v-if="!embedded" class="header">
      <div v-if="$slots.header && !expanded" class="portrait"><slot name="header" :write="writeToSession" :running="running" :busy="busy" /></div>
      <div class="tabs" role="tablist" aria-label="Chat or log">
        <button role="tab" :aria-selected="view === 'chat'" :class="{ active: view === 'chat' }" @click="setView('chat')">CHAT</button>
        <button role="tab" :aria-selected="view === 'log'" :class="{ active: view === 'log' }" @click="setView('log')">LOG</button>
        <button v-if="hasProfile" role="tab" :aria-selected="view === 'profile'" :class="{ active: view === 'profile' }" @click="setView('profile')">PROFILE</button>
        <button v-if="hasBrain()" role="tab" :aria-selected="view === 'brain'" :class="{ active: view === 'brain' }" @click="setView('brain')">BRAIN</button>
        <span class="spacer"></span>
        <span v-if="dreaming()" class="answering" :title="`${dreaming().label} answers in the chat now`">Answering: {{ dreaming().label }}</span>
        <button
          class="widen"
          :title="expanded ? 'Back beside the widgets' : 'Fill the screen'"
          :aria-label="expanded ? 'Back beside the widgets' : 'Fill the screen'"
          @click="expanded = !expanded"
        >{{ expanded ? '⤡' : '⤢' }}</button>
      </div>
    </div>

    <QuickActions v-if="isMain && view !== 'profile' && view !== 'brain' && !dreaming()" :running="running" :write="writeToSession" :settings-stamp="settingsStamp" />

    <p v-if="running && noticeLine()" class="model-notice" role="status">
      <span>{{ noticeLine() }}</span>
      <button title="Close" aria-label="Close" @click="closedNotice = noticeKey(notice)">×</button>
    </p>
    <div v-if="running && showsCard(freshState)" class="fresh-card" role="alertdialog" :aria-label="`${companion} asks to start fresh`">
      <p>{{ cardWords(contextPercent) }}</p>
      <div class="fresh-buttons">
        <button class="quiet" @click="freshState = notNow(freshState)">Not now</button>
        <button @click="startFresh">Start fresh</button>
      </div>
    </div>
    <p v-if="atLimit && hasBrain() && !dreaming() && view === 'chat'" class="model-notice" role="status">
      <span>{{ companion }} rests until the limit opens again. Another brain can answer meanwhile.</span>
      <button @click="setView('brain')">Choose one</button>
    </p>
    <p v-if="fullLine" class="model-notice" role="status">
      <span>{{ fullLine }}</span>
      <button title="Close" aria-label="Close" @click="fullLine = ''">×</button>
    </p>

    <div class="body">
    <div v-show="view === 'log' && (!dreaming() || terminalLog)" ref="surface" class="surface"></div>
    <ToLatestButton v-if="view === 'log' && (!dreaming() || terminalLog) && logAt.away" :unseen="logAt.unseen" @go="logToLatest" />
    <div v-if="view === 'log' && dreaming()" class="profile-area" :class="{ over: terminalLog }">
      <button class="link-button" @click="terminalLog = !terminalLog">{{ terminalLog ? `${dreaming().label}'s day` : `${companion}'s own terminal` }}</button>
      <BrainLog v-if="!terminalLog" :card="dreaming()" />
    </div>
    <!-- kept while another tab shows: its draft, and a reply on its way, live in it -->
    <div v-if="dreaming()" v-show="view === 'chat'" class="chat-area">
      <BrainChat ref="brainChat" :key="dreaming().kind + dreaming().model + dreaming().label" :state="brain.state.value" :card="dreaming()" :companion="companion" :visible="view === 'chat' && shown" :use="brain.use" :refused="brain.problem.value" @replied="emit('replied')" />
    </div>
    <div v-show="view === 'chat' && !dreaming()" class="chat-area">
      <ChatView
        ref="chat"
        :running="running"
        :visible="view === 'chat' && shown && !dreaming()"
        :write="writeToSession"
        :read-screen="screenLines"
        :companion="companion"
        :room="chatRoom"
        :cli="activeProvider || cli"
        :settings-stamp="settingsStamp"
        @show-log="setView('log')"
        @limit="atLimit = $event"
        @busy="busy = $event; emit('busy', $event)"
        @replied="emit('replied')"
        @context="contextPercent = $event?.percent ?? null; emit('context', $event)"
      />
    </div>

    <div v-if="view === 'profile'" class="profile-area">
      <ProfileView :shown="view === 'profile'" :companion="companion" :settings-stamp="settingsStamp" @settings="emit('settings', 'database')" />
    </div>

    <div v-if="view === 'brain' && hasBrain()" class="profile-area">
      <BrainView :brain="brain" :companion="companion" :wide="expanded" @settings="emit('settings', 'database')" />
    </div>

    <div v-if="dropping && view !== 'profile' && view !== 'brain' && !dreaming()" class="drop-hint">{{ view === 'chat' ? `Drop to share with ${companion}` : 'Drop to type the path into the Log' }}</div>

    <div v-if="!running && view !== 'profile' && view !== 'brain' && !(dreaming() && (view === 'chat' || !terminalLog))" class="asleep">
      <p v-if="embedded" class="title">{{ ended ? 'The session in this project ended.' : `${companion} is not working here yet.` }}</p>
      <p v-else class="title">{{ ended ? `${companion}'s session ended.` : `${companion} is resting.` }}</p>
      <p class="message">{{ problem || status.message }}</p>
      <div class="buttons">
        <button class="primary" :disabled="!status.ready" @click="wake({ greet: true })">Wake {{ companion === 'Your companion' ? 'your companion' : companion }}{{ embedded ? ' here' : '' }}</button>
        <button v-if="!embedded && restingFresh({ offersFresh, freshRetry }) === 'retry'" :disabled="!status.ready || freshState === 'running'" title="Try the fresh start again: your companion wakes from its memory and carries our latest talk" @click="startFresh">Start fresh</button>
        <button v-else-if="!embedded && restingFresh({ offersFresh, freshRetry }) === 'new'" :disabled="!status.ready" title="A new talk: your companion wakes from its memory, and what was said but not saved stays in the last one" @click="wake({ greet: true, fresh: true })">Start fresh</button>
        <button v-if="status.fix === 'setup'" @click="emit('setup')">Open setup</button>
        <button v-if="status.fix === 'settings' || status.fix === 'install'" @click="emit('settings')">Settings</button>
      </div>
    </div>
    </div>

    <div v-if="!expanded && !embedded" class="handle" title="Drag to widen" @pointerdown="startDrag"></div>
  </section>
</template>

<style scoped>
.terminal-panel {
  position: absolute;
  /* one place for every theme (a theme's own panel place is not applied any more) */
  top: var(--panel-top, 3%);
  bottom: var(--panel-bottom, 3%);
  left: var(--panel-left, 1.6%);
  right: var(--panel-right, auto);
  width: var(--panel-width, 31%);
  height: var(--panel-height, auto);
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px 6px 14px 16px;
  background: var(--panel-background);
  border: 1px solid var(--line);
  border-radius: 14px;
  -webkit-backdrop-filter: blur(var(--glass-blur)); backdrop-filter: blur(var(--glass-blur));
  box-sizing: border-box;
}

.terminal-panel.wide {
  top: 16px;
  bottom: 16px;
  left: 16px;
  right: auto;
  width: calc(100% - 32px);
  height: auto;
}

/* A DEV tab's session: it fills its place in the tab instead of floating over HOME. */
.terminal-panel.embedded {
  position: relative;
  inset: auto;
  flex: 1;
  width: auto;
  height: auto;
  min-width: 0;
  min-height: 0;
  padding: 12px 6px 12px 14px;
}

.header {
  display: flex;
  flex-direction: column;
  gap: 10px;
  flex: none;
}

.tabs {
  display: flex;
  align-items: center;
  gap: 4px;
  padding-right: 10px;
  border-bottom: 1px solid var(--line);
}

.tabs button {
  padding: 6px 14px;
  border: 0;
  border-bottom: 2px solid transparent;
  border-radius: 0;
  background: none;
  color: var(--text-dim);
  font-size: 12px;
  letter-spacing: 0.14em;
}

.tabs button.active {
  color: var(--text);
  border-bottom-color: var(--accent);
}

.tabs .spacer {
  flex: 1;
}

.tabs .widen {
  padding: 4px 8px;
  font-size: 16px;
  letter-spacing: 0;
}

/* the way back to the brain's day, over the terminal it opened */
.profile-area.over { position: absolute; z-index: 2; top: 4px; right: 12px; }

.link-button { align-self: flex-end; padding: 4px 10px; border: 1px solid var(--line); border-radius: 8px; background: var(--panel-background); color: var(--text); font-size: 12px; cursor: pointer; }

.answering { overflow: hidden; color: var(--accent); font-size: 12px; text-overflow: ellipsis; white-space: nowrap; }

.chat-area {
  display: flex;
  flex: 1;
  min-width: 0;
  min-height: 0;
}

.profile-area {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
}

.chat-soon {
  margin: auto;
  font-size: 13px;
  color: var(--text-dim);
}

.fresh-card {
  margin: 6px 10px;
  padding: 10px 12px;
  border: 1px solid color-mix(in srgb, var(--warn) 45%, var(--line));
  border-radius: 10px;
  background: var(--widget-background);
  font-size: 13px;
}
.fresh-card p {
  margin: 0 0 8px;
}
.fresh-buttons {
  display: flex;
  gap: 8px;
  justify-content: flex-end;
}
.model-notice {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0;
  padding: 4px 10px;
  font-size: 12px;
  color: var(--text-dim);
}

.model-notice span {
  flex: 1;
}

.model-notice button {
  padding: 0 6px;
  border: none;
  background: none;
  color: inherit;
  cursor: pointer;
}

.body {
  position: relative;
  display: flex;
  flex: 1;
  min-height: 0;
}

.surface {
  flex: 1;
  min-width: 0;
  min-height: 0;
}

.surface :deep(.xterm-viewport) {
  background-color: transparent !important;
  scrollbar-width: var(--scrollbar-width);
  scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);
}

.surface :deep(.xterm-viewport::-webkit-scrollbar) {
  width: 8px;
}

.surface :deep(.xterm-viewport::-webkit-scrollbar-track) {
  background: transparent;
}

.surface :deep(.xterm-viewport::-webkit-scrollbar-thumb) {
  background: var(--scrollbar-thumb);
  border-radius: 4px;
}

.drop-hint {
  position: absolute;
  inset: 6px 16px 6px 6px;
  z-index: 6;
  display: grid;
  place-items: center;
  border: 2px dashed var(--accent);
  border-radius: 14px;
  background: color-mix(in srgb, var(--accent) 14%, rgba(4, 10, 30, 0.6));
  color: var(--text);
  font-size: 15px;
  pointer-events: none;
}

.asleep {
  position: absolute;
  inset: 0 10px 0 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding: 24px;
  text-align: center;
  border-radius: 14px;
  background: var(--panel-background);
}

.title {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
}

.message {
  margin: 0 0 8px;
  max-width: 420px;
  font-size: 13px;
  color: var(--text-dim);
}

.buttons {
  display: flex;
  gap: 8px;
}

button {
  padding: 8px 16px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: none;
  color: var(--text);
  font: inherit;
  font-size: 14px;
  cursor: pointer;
}

button.primary {
  background: var(--accent);
  border-color: var(--accent);
  color: #07142e;
  font-weight: 600;
}

button:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

button:hover:not(:disabled) {
  filter: brightness(1.12);
}

button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.handle {
  position: absolute;
  top: 12px;
  right: -5px;
  bottom: 12px;
  width: 10px;
  cursor: ew-resize;
}

.handle:hover {
  background: linear-gradient(to right, transparent 4px, var(--accent) 4px, var(--accent) 6px, transparent 6px);
}
</style>
