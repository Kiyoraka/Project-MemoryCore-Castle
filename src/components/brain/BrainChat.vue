<script setup>
// HOME's chat while a dream brain answers: its own talk, kept in its own house. The main companion's chat waits
// underneath as it was; the phone, the bridges and the chat room still reach the main companion only.
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import ChatComposer from '../ChatComposer.vue'
import ChatEntries from '../ChatEntries.vue'
import ImageViewer from '../ImageViewer.vue'
import { buildItems } from '../chatItems.js'
import { brainClear, brainCompact, brainMedia, brainSay, brainTalk, chatHistory, mediaLink, onBrainStream } from '../../api/castle.js'
import { entriesOf, localTime, meterOf, recentLines } from './brain.js'
import { oneAtATime } from './oneAtATime.js'
import { follow } from '../sound.js'

const props = defineProps({
  state: { type: Object, required: true },
  card: { type: Object, required: true },
  companion: { type: String, default: 'Your companion' },
  visible: { type: Boolean, default: true },
  use: { type: Function, required: true },
  // why the last `use` was refused
  refused: { type: String, default: '' },
})
const emit = defineEmits(['replied'])

const talk = ref([])
const growing = ref(null) // { atMs, text } while it writes
const sent = ref(null) // the member's line on its way
const problem = ref('')
const say = (words) => (problem.value = words)
const { now: busy, run: doing } = oneAtATime(say) // 'answer' | 'clear' | 'compact'
// a voice or a picture is made beside the talk: the next line can go meanwhile
const { now: making, run: makeOne } = oneAtATime(say) // 'voice' | 'picture'
const list = ref(null)
const composer = ref(null)
const media = ref({})
const durations = ref({})
const playing = ref(null)
const viewer = ref(null)
const player = new Audio()
follow(player)
player.onended = () => (playing.value = null)
let stop = null
let gone = false
let spokenNext = null // a reply whose voice waits for the one being made

const label = computed(() => props.card.label)
const entries = computed(() => {
  const out = entriesOf(talk.value, label.value)
  if (sent.value) out.push({ id: 'brain-sent', role: 'member', text: sent.value.text, at: sent.value.at, state: 'sending' })
  if (growing.value?.text) out.push({ id: 'brain-growing', role: 'companion', by: label.value, text: growing.value.text, at: new Date().toISOString() })
  return out
})
const items = computed(() => buildItems(entries.value, null))
const meter = computed(() => meterOf(talk.value))
const lastReply = computed(() => talk.value.findLast((l) => l.who === 'companion'))

function keep(lines) {
  talk.value = lines
  for (const path of lines.flatMap((l) => [l.voice, l.picture]).filter(Boolean)) media.value[path] = mediaLink(path)
}
async function read() {
  try {
    keep(await brainTalk())
  } catch (reason) {
    problem.value = String(reason)
  }
  await nextTick()
  list.value?.toBottom()
}

async function send(text) {
  const words = text.trim().toLowerCase()
  if (words === '/clear' || words === '/new') return clear()
  if (words === '/compact') return compact()
  const at = new Date()
  const went = await doing('answer', async () => {
    sent.value = { text, at: at.toISOString(), atMs: at.getTime() }
    await nextTick()
    list.value?.toBottom()
    try {
      // HOME's own lines are not even read unless the member ticked them
      const recent = props.state.choice.told.recent ? recentLines(await chatHistory()) : []
      const lines = await brainSay(text, recent, localTime(at), at.getTime())
      emit('replied')
      keep([...talk.value, ...lines])
    } finally {
      sent.value = null
      growing.value = null
    }
  })
  if (went && props.state.choice.voice && props.state.canSpeak) make('voice', lastReply.value)
  await nextTick()
  list.value?.toBottom()
  // a line that was kept but got no answer shows in the talk again; the box gets the words back
  if (!went) await quietly(read)
  return went
}
async function quietly(work) {
  const said = problem.value
  await work()
  problem.value = said || problem.value
}
const clear = () => doing('clear', async () => { await brainClear(); keep([]) })
/** The main companion again; when that is refused, its reason stays under the box. */
async function restNow() {
  problem.value = ''
  if (!(await props.use(''))) problem.value = props.refused
}
const compact = () => doing('compact', async () => { await brainCompact(); keep([]) })

async function make(kind, line) {
  if (!line) return
  // a reply that came while another is being made is spoken after it: the newest one
  if (making.value) {
    if (kind === 'voice') spokenNext = line
    return
  }
  await makeOne(kind, async () => {
    const path = await brainMedia(kind, line.atMs)
    keep(talk.value.map((l) => (l.who === 'companion' && l.atMs === line.atMs ? { ...l, [kind]: path } : l)))
    if (kind === 'voice') play({ path })
  })
  const next = spokenNext
  spokenNext = null
  if (next && !gone) make('voice', next)
}
function play(entry) {
  if (gone) return // a voice that was still being made when the brain was left
  player.src = media.value[entry.path] ?? mediaLink(entry.path)
  player.play().then(() => (playing.value = entry.path)).catch(() => (playing.value = null))
}
function toggle(entry) {
  if (playing.value !== entry.path) return play(entry)
  player.pause()
  playing.value = null
}

/** A brain is given words only: a file dropped here is not taken, and it says so. */
const refuseFiles = () => (problem.value = `${label.value} reads words only, so a file cannot be given to it.`)
const addText = (text) => composer.value?.addText(text)
defineExpose({ addText, refuseFiles })

onMounted(async () => {
  read()
  const off = await onBrainStream((piece) => {
    if (piece.atMs !== sent.value?.atMs) return
    const follow = list.value?.nearBottom() ?? true
    growing.value = piece
    if (follow) nextTick(() => list.value?.toBottom())
  }).catch(() => null)
  if (gone) off?.()
  else stop = off
})
onBeforeUnmount(() => {
  gone = true
  stop?.()
  player.pause()
})
</script>

<template>
  <div class="chat brain-chat">
    <div class="who" role="status">
      <span><b>{{ label }}</b> answers while {{ companion }} rests<template v-if="card.model"> · {{ card.model }}</template></span>
      <button :disabled="busy === 'answer'" @click="restNow">Use {{ state.mainLabel }}</button>
    </div>
    <p v-if="!talk.length && !sent" class="empty">A fresh talk with {{ label }}. It is kept in its own house, never in {{ companion }}'s memory.</p>
    <ChatEntries
      ref="list" status="ok" :items="items" :typing="busy === 'answer' && !growing?.text" :media="media" :durations="durations" :playing="playing" :companion="label" cli=""
      @open-picture="viewer = $event" @toggle-voice="toggle" @play-voice="play"
    />
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
    <ChatComposer ref="composer" :running="!busy" :placeholder="busy === 'answer' ? `${label} is answering…` : `Talk to ${label}`" :companion="label" :media="media" :load-path="() => {}" :pixels-of="async () => null" :send="send" :visible="visible" />
    <div class="strip">
      <span v-if="meter?.percent != null" class="meter" :title="`${meter.tokens.toLocaleString()} tokens`"><i :style="{ width: meter.percent + '%' }"></i><b>{{ meter.percent }}%</b></span>
      <span v-else-if="meter" class="tokens">{{ meter.tokens.toLocaleString() }} tokens</span>
      <span class="spacer"></span>
      <button v-if="state.choice.pictures && state.canDraw && lastReply && !lastReply.picture" :disabled="!!busy || !!making" @click="make('picture', lastReply)">{{ making === 'picture' ? 'Drawing…' : 'Draw this' }}</button>
      <button :disabled="!!busy || !!making || !talk.length" title="Fold the talk into short notes and go on" @click="compact">{{ busy === 'compact' ? 'Folding…' : 'Compact' }}</button>
      <button :disabled="!!busy || !!making || !talk.length" title="Begin a fresh talk. This one stays in its house" @click="clear">Clear</button>
    </div>
    <ImageViewer v-if="viewer" :pictures="[{ path: viewer, name: viewer.split(/[\\/]/).pop(), url: media[viewer] }]" :start="0" @close="viewer = null" />
  </div>
</template>

<style scoped>
.brain-chat { display: flex; flex: 1; flex-direction: column; gap: 8px; min-width: 0; min-height: 0; }
.who { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 6px 10px; border: 1px solid color-mix(in srgb, var(--accent) 40%, var(--line)); border-radius: 10px; background: color-mix(in srgb, var(--accent) 10%, transparent); color: var(--text); font-size: 12.5px; }
.who span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.empty { margin: 8px 4px 0; color: var(--text-dim); font-size: 13px; }
.problem { margin: 0; color: var(--warn); font-size: 12.5px; }
.strip { display: flex; align-items: center; gap: 8px; color: var(--text-dim); font-size: 12px; }
.spacer { flex: 1; }
.meter { position: relative; width: 96px; height: 14px; overflow: hidden; border: 1px solid var(--line); border-radius: 999px; }
.meter i { position: absolute; inset: 0 auto 0 0; background: color-mix(in srgb, var(--accent) 45%, transparent); }
.meter b { position: absolute; inset: 0; color: var(--text); font-size: 10px; font-weight: 500; line-height: 13px; text-align: center; }
button { flex: none; padding: 4px 10px; border: 1px solid var(--line); border-radius: 8px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
button:hover:not(:disabled), button:focus-visible { border-color: var(--accent); outline: none; }
button:disabled { opacity: 0.5; cursor: default; }
</style>
