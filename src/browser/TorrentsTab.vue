<script setup>
// The TORRENTS side of BROWSER's Downloads panel (torrents.rs, the Keep's torrents-1): a magnet link
// or a .torrent file in, one card per torrent with its bar, peers and speed and a chip for its state,
// pause, resume and remove (asked inline before files go), Open quarantine on a held one and Show in
// folder on a clean one. Every torrent waits in quarantine until the Sentinel has looked, and none
// ever seeds.
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { onTorrentsState, torrentAdd, torrentChoose, torrentChooseFile, torrentFiles, torrentOpenFolder, torrentPause, torrentRemove, torrentResume, torrentSettings, torrentSettingsSave, torrentsList } from '../api/castle.js'
import SettingSwitch from '../components/settings/SettingSwitch.vue'
import { bytesWords, chosenWords, isMagnet, limitWords, speedKb, speedMb, tCard } from './browserview.js'

const torrents = ref([])
const magnet = ref('')
const problem = ref('')
// the card asking before it is removed: its id
const removing = ref('')
let unlisten = null

// The Limits: speeds, connections and how peers are found. The fields hold what is typed until it is kept.
const limits = ref(null)
const limitsOpen = ref(false)
const fields = ref({ down: '', up: '', peers: '' })
function showLimits(s) {
  limits.value = s
  fields.value = { down: speedMb(s.downKb), up: speedMb(s.upKb), peers: s.peers ? String(s.peers) : '' }
}

const keepLimits = (patch = {}) =>
  act(async () => {
    const downKb = speedKb(fields.value.down)
    const upKb = speedKb(fields.value.up)
    const peers = Number(String(fields.value.peers).trim())
    if (downKb === null || upKb === null || !Number.isInteger(peers) || peers < 0) throw new Error('A limit is a number. Leave it empty for none.')
    showLimits(await torrentSettingsSave({ ...limits.value, downKb: Math.min(downKb, 1024 * 1024), upKb: Math.min(upKb, 1024 * 1024), peers: Math.min(peers, 500), ...patch }))
  })

// The files of one torrent at a time, with the ones ticked. A torrent that waits for the choice opens by itself, once.
const choosing = ref({ id: '', files: [], wanted: [] })
const offered = new Set()
const openFiles = (id) =>
  act(async () => {
    if (choosing.value.id === id) return void (choosing.value = { id: '', files: [], wanted: [] })
    const files = await torrentFiles(id)
    choosing.value = { id, files, wanted: files.filter((f) => f.wanted).map((f) => f.index) }
  })
const tickAll = () => {
  const c = choosing.value
  c.wanted = c.wanted.length === c.files.length ? [] : c.files.map((f) => f.index)
}
const keepFiles = () =>
  act(async () => {
    await torrentChoose(choosing.value.id, [...choosing.value.wanted])
    choosing.value = { id: '', files: [], wanted: [] }
  })
watch(torrents, (list) => {
  const waiting = list.find((t) => t.choosing && t.state === 'paused' && !offered.has(t.id))
  if (waiting && !choosing.value.id) {
    offered.add(waiting.id)
    openFiles(waiting.id)
  }
  // finished or removed while its list was open
  if (choosing.value.id && !list.some((t) => t.id === choosing.value.id && ['running', 'paused'].includes(t.state))) choosing.value = { id: '', files: [], wanted: [] }
})

async function act(work) {
  problem.value = ''
  try {
    await work()
  } catch (reason) {
    problem.value = reason?.message ?? String(reason)
  }
}

const add = () =>
  act(async () => {
    if (!isMagnet(magnet.value)) throw new Error('Paste a magnet link (magnet:?xt=urn:btih:...).')
    await torrentAdd(magnet.value.trim(), null)
    magnet.value = ''
    torrents.value = await torrentsList().catch(() => torrents.value)
  })

const chooseFile = () =>
  act(async () => {
    if (await torrentChooseFile()) torrents.value = await torrentsList().catch(() => torrents.value)
  })

const remove = (id, keepFiles) =>
  act(async () => {
    await torrentRemove(id, keepFiles)
    removing.value = ''
  })

onMounted(async () => {
  torrentSettings().then(showLimits, () => {})
  torrents.value = await torrentsList().catch(() => [])
  unlisten = await onTorrentsState((list) => (torrents.value = list))
})
onBeforeUnmount(() => unlisten?.())
</script>

<template>
  <div class="paste">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 4v7a7 7 0 0 0 14 0V4h-4v7a3 3 0 0 1-6 0V4zM5 8h4M15 8h4" /></svg>
    <input v-model="magnet" spellcheck="false" placeholder="Paste a magnet link" @keydown.enter="add" />
    <button class="go" @click="add">Add</button>
    <button class="go quiet" title="Add a .torrent file from this computer" @click="chooseFile">File…</button>
  </div>
  <p class="direct" title="For files you have the right to download.">Torrents connect directly from this computer, even while the browser's VPN is on. Each one waits in quarantine until the Sentinel has looked, and it stops sharing the moment it is downloaded.</p>
  <template v-if="limits">
    <div class="ask-first"><span>Choose files before a torrent starts</span><SettingSwitch :model-value="limits.choose" label="Choose files before a torrent starts" @update:model-value="keepLimits({ choose: $event })" /></div>
    <button class="limits-button" type="button" :aria-expanded="limitsOpen" @click="limitsOpen = !limitsOpen"><span>Limits</span><small>{{ limitWords(limits) }}</small></button>
    <form v-if="limitsOpen" class="limits" @submit.prevent="keepLimits()">
      <label><span>Download speed</span><input v-model="fields.down" inputmode="decimal" placeholder="No limit" @change="keepLimits()" /><small>MB/s</small></label>
      <label><span>Upload speed</span><input v-model="fields.up" inputmode="decimal" placeholder="No limit" @change="keepLimits()" /><small>MB/s</small></label>
      <label><span>Connections for each torrent</span><input v-model="fields.peers" inputmode="numeric" placeholder="128" @change="keepLimits()" /><small></small></label>
      <div class="row"><span>Find peers without a tracker (DHT)</span><SettingSwitch :model-value="limits.dht" label="Find peers without a tracker (DHT)" @update:model-value="keepLimits({ dht: $event })" /></div>
      <p class="when">A new speed settles within a minute. Connections (at least 20) count for the next torrent you add. For torrents already here, and for DHT, restart Castle. Without DHT a magnet link that names no tracker finds only peers on your own network.</p>
    </form>
  </template>
  <p v-if="problem" class="problem">{{ problem }}</p>

  <div class="cards">
    <p v-if="!torrents.length" class="empty">No torrents yet. Paste a magnet link, or click one on a page.</p>
    <article v-for="t in torrents" :key="t.id" class="card" :class="tCard(t).colour">
      <div class="body">
        <b class="name" :title="t.path">{{ t.name }}</b>
        <div class="bar"><span :style="{ width: `${tCard(t).percent}%` }" /></div>
        <div class="foot">
          <small class="line">{{ tCard(t).line }}</small>
          <span class="chip" :class="tCard(t).colour">{{ tCard(t).chip }}</span>
        </div>
        <form v-if="choosing.id === t.id" class="files" @submit.prevent="keepFiles">
          <ul>
            <li v-for="f in choosing.files" :key="f.index">
              <label :title="f.path"><input v-model="choosing.wanted" type="checkbox" :value="f.index" /><span>{{ f.path }}</span><small>{{ bytesWords(f.size) }}</small></label>
            </li>
          </ul>
          <div class="ask">
            <button type="submit" class="text" :disabled="!choosing.wanted.length">Download these</button>
            <button type="button" class="text" @click="tickAll">{{ choosing.wanted.length === choosing.files.length ? 'None' : 'All' }}</button>
            <small>{{ chosenWords(choosing.files, choosing.wanted) }}</small>
          </div>
        </form>
        <div v-if="removing === t.id" class="ask">
          <span>Remove {{ t.name }}?</span>
          <button v-if="t.state !== 'clean'" class="text" @click="remove(t.id, false)">Delete its files</button>
          <button class="text" @click="remove(t.id, true)">Keep the files</button>
          <button class="text" @click="removing = ''">Cancel</button>
        </div>
      </div>
      <div class="buttons">
        <button v-if="t.files > 1 && ['running', 'paused'].includes(t.state)" class="text" :aria-expanded="choosing.id === t.id" @click="openFiles(t.id)">Files</button>
        <button v-if="tCard(t).canPause" title="Pause" @click="act(() => torrentPause(t.id))">
          <svg viewBox="0 0 24 24"><path d="M9 6v12M15 6v12" /></svg>
        </button>
        <button v-if="tCard(t).canResume" title="Resume" @click="act(() => torrentResume(t.id))">
          <svg viewBox="0 0 24 24"><path d="M8 5l11 7-11 7z" /></svg>
        </button>
        <button v-if="t.state === 'held'" class="text" @click="act(() => torrentOpenFolder(t.id))">Open quarantine</button>
        <button v-else-if="t.state === 'clean'" class="text" @click="act(() => torrentOpenFolder(t.id))">Show in folder</button>
        <button title="Remove" @click="removing = t.id">
          <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6 6 18" /></svg>
        </button>
      </div>
    </article>
  </div>
</template>

<style scoped>
.paste {
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: color-mix(in srgb, var(--background) 70%, transparent);
}
.paste svg {
  width: 18px;
  height: 18px;
  flex: none;
  fill: none;
  stroke: var(--text-dim);
  stroke-width: 1.7;
}
.paste input {
  flex: 1;
  min-width: 0;
  border: 0;
  background: transparent;
  color: var(--text);
  font: inherit;
  outline: none;
}
.go {
  padding: 6px 14px;
  border: 0;
  border-radius: 9px;
  background: var(--accent);
  color: var(--background);
  font: inherit;
  font-weight: 600;
  cursor: pointer;
}
.go.quiet {
  background: transparent;
  color: var(--text);
  border: 1px solid var(--line);
  font-weight: 400;
}
.direct {
  margin: 0;
  font-size: 12px;
  color: #f5b452;
}
.problem {
  margin: 0;
  color: #e65a6e;
}
.ask-first {
  display: flex;
  gap: 10px;
  align-items: center;
  justify-content: space-between;
  padding: 0 12px;
}
.files ul {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-height: 220px;
  margin: 0 0 8px;
  padding: 0;
  overflow: auto;
  list-style: none;
  scrollbar-width: var(--scrollbar-width);
  scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);
}
.files label {
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 3px 4px;
  font-size: 12.5px;
  cursor: pointer;
}
.files input {
  flex: none;
  accent-color: var(--accent);
}
.files label span {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
.files small {
  flex: none;
  color: var(--text-dim);
}
.text:disabled {
  opacity: 0.45;
  cursor: default;
}
.limits-button {
  display: flex;
  gap: 10px;
  align-items: baseline;
  justify-content: space-between;
  padding: 7px 12px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: transparent;
  color: var(--text);
  font: inherit;
  text-align: left;
  cursor: pointer;
}
.limits-button small,
.limits small,
.when {
  color: var(--text-dim);
}
.limits {
  display: flex;
  flex: none;
  flex-direction: column;
  gap: 8px;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 12px;
}
.limits label,
.limits .row {
  display: flex;
  gap: 8px;
  align-items: center;
}
.limits span {
  flex: 1;
}
.limits input {
  width: 84px;
  box-sizing: border-box;
  padding: 5px 8px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font: inherit;
}
.limits small {
  width: 34px;
}
.when {
  margin: 0;
  font-size: 12px;
}
.cards {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 10px;
  overflow-y: auto;
}
.empty {
  margin: 20px 0;
  text-align: center;
  color: var(--text-dim);
}
.card {
  display: flex;
  gap: 12px;
  align-items: flex-start;
  padding: 14px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 14px;
  background: color-mix(in srgb, var(--background) 75%, transparent);
}
.card.gold {
  border-color: rgba(230, 194, 122, 0.45);
}
.card.coral {
  border-color: rgba(230, 90, 110, 0.45);
}
.body {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}
.name {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-weight: 500;
}
.bar {
  height: 7px;
  border-radius: 4px;
  background: rgba(255, 255, 255, 0.1);
  overflow: hidden;
}
.bar span {
  display: block;
  height: 100%;
  border-radius: 4px;
  transition: width 0.4s;
}
.mint .bar span {
  background: #7ee0b4;
}
.amber .bar span {
  background: #f5b452;
}
.gold .bar span {
  background: #f2c860;
}
.coral .bar span {
  background: #e65a6e;
}
.accent .bar span {
  background: var(--accent);
}
.foot {
  display: flex;
  gap: 8px;
  align-items: center;
  justify-content: space-between;
}
.line {
  color: var(--text-dim);
}
.chip {
  flex: none;
  max-width: 60%;
  padding: 2px 9px;
  border-radius: 999px;
  font-size: 11.5px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  border: 1px solid currentColor;
}
.chip.mint {
  color: #7ee0b4;
}
.chip.amber {
  color: #f5b452;
}
.chip.gold {
  color: #f2c860;
}
.chip.coral {
  color: #e65a6e;
}
.chip.accent {
  color: var(--accent);
}
.ask {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
  font-size: 12.5px;
}
.buttons {
  display: flex;
  flex: none;
  gap: 6px;
  align-items: center;
}
.buttons button {
  display: grid;
  place-items: center;
  min-width: 30px;
  height: 30px;
  padding: 0 6px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  cursor: pointer;
}
.buttons svg {
  width: 16px;
  height: 16px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.text {
  padding: 4px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font: inherit;
  font-size: 12.5px;
  cursor: pointer;
}
</style>
