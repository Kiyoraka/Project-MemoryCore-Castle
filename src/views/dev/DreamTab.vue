<script setup>
// Another brain at work in a DEV project (Kiyo's pick castle-dream-dev-tab-1): its steps on the left, its branch, what
// it changed and See changes · Merge · Drop on the right. It works in a copy; the member's own files are untouched
// until they press Merge, and nothing here ever pushes.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import DiffView from './DiffView.vue'
import { onRealityWork, realityChanges, realityDecide, realityList, realityStart, realityStop } from '../../api/castle.js'

const props = defineProps({
  folder: { type: String, required: true },
  name: { type: String, default: '' },
  brain: { type: String, default: 'Codex' },
  shown: { type: Boolean, default: true },
})
const works = ref([])
const branch = ref('') // the one on show; '' is a new task
const changes = ref(null)
const task = ref('')
const busy = ref('')
const problem = ref('')
const asking = ref(false) // Drop asks once
const diff = ref(null)
const work = computed(() => works.value.find((w) => w.branch === branch.value) ?? null)
const working = computed(() => work.value?.state === 'working')
const STATE = { working: 'Working…', waiting: 'Done', nothing: 'Nothing to change', failed: 'Not finished', stopped: 'Stopped' }

async function read() {
  try {
    const list = await realityList(props.folder)
    works.value = list
    if (!list.some((w) => w.branch === branch.value)) branch.value = list.at(-1)?.branch ?? ''
  } catch (reason) {
    problem.value = String(reason)
  }
}
async function readChanges() {
  changes.value = null
  asking.value = false
  if (work.value?.state !== 'waiting') return
  const mine = branch.value
  try {
    const answer = await realityChanges(props.folder, mine)
    if (mine === branch.value) changes.value = answer
  } catch (reason) {
    problem.value = String(reason)
  }
}
watch(() => props.folder, () => { branch.value = ''; works.value = []; problem.value = ''; read() })
watch(() => `${branch.value} ${work.value?.state}`, readChanges, { immediate: true })
let stop = null
let gone = false
onMounted(async () => {
  read()
  const off = await onRealityWork(read).catch(() => null)
  if (gone) off?.()
  else stop = off
})
onBeforeUnmount(() => {
  gone = true
  stop?.()
})

async function doing(what, run) {
  if (busy.value) return
  busy.value = what
  problem.value = ''
  try {
    await run()
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = ''
  }
}
const start = () => doing('start', async () => {
  const made = await realityStart(props.folder, task.value)
  task.value = ''
  await read()
  branch.value = made.branch
})
const decide = (merge) => doing(merge ? 'merge' : 'drop', async () => {
  await realityDecide(props.folder, branch.value, merge)
  branch.value = ''
  await read()
})
const end = () => doing('stop', () => realityStop())
</script>

<template>
  <div class="dream">
    <section class="steps" aria-live="polite">
      <template v-if="work">
        <p v-for="(s, i) in work.steps" :key="i" class="step"><span aria-hidden="true">✓</span>{{ s }}</p>
        <p v-if="working" class="step going"><span aria-hidden="true">•</span>{{ work.steps.length ? `${brain} is working…` : `${brain} is reading your task…` }}</p>
        <p v-else-if="work.account && work.steps.at(-1) !== work.account" class="account">{{ work.account }}</p>
      </template>
      <div v-else class="empty">
        <p class="title">Give {{ brain }} one task in {{ name }}</p>
        <p>It works alone in a copy of the project's saved state, on a branch of its own. It has no internet and cannot see your other folders. You decide what happens with the result.</p>
      </div>
    </section>

    <aside class="card">
      <template v-if="work">
        <p class="branch" :title="work.branch"><span aria-hidden="true">⎇</span> {{ work.branch }}</p>
        <h2>{{ work.task }}</h2>
        <p class="state" :class="work.state">{{ STATE[work.state] }}</p>
        <ul v-if="changes?.files.length" class="files">
          <li v-for="f in changes.files" :key="f.path"><span :title="f.path">{{ f.path }}</span><b v-if="f.added" class="add">+{{ f.added }}</b><b v-if="f.removed" class="gone">−{{ f.removed }}</b><small v-if="f.added === null">not text</small></li>
        </ul>
        <p class="safe">Your own files are untouched</p>
        <p v-if="work.unsaved" class="dim">You had unsaved changes when it began; its copy does not have them.</p>
        <template v-if="work.state === 'waiting'">
          <button :disabled="!changes" @click="diff = changes.diff">See changes</button>
          <button class="main" :disabled="!!busy || !changes" @click="decide(true)">{{ busy === 'merge' ? 'Merging…' : 'Merge' }}</button>
          <button v-if="!asking" :disabled="!!busy" @click="asking = true">Drop</button>
          <div v-else class="ask" role="alertdialog" aria-label="Drop this work?"><span>Its branch and copy are deleted.</span><button class="bad" :disabled="!!busy" @click="decide(false)">Drop it</button><button @click="asking = false">Keep</button></div>
        </template>
        <button v-else-if="working" :disabled="!!busy" @click="end">Stop</button>
        <button v-if="!working" class="quiet" @click="branch = ''; problem = ''">New task</button>
      </template>
      <template v-else>
        <label>The task <textarea v-model="task" rows="7" maxlength="8000" placeholder="Fix the price rounding in the cart, and run its tests" @keydown.ctrl.enter="start"></textarea></label>
        <button class="main" :disabled="!!busy || !task.trim()" @click="start">{{ busy === 'start' ? 'Making the copy…' : `Give it to ${brain}` }}</button>
      </template>
      <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
      <nav v-if="works.length > (work ? 1 : 0)" class="others" aria-label="Its other work here">
        <button v-for="w in works.filter((x) => x.branch !== branch)" :key="w.branch" class="quiet" :title="w.branch" @click="branch = w.branch">{{ w.task }}<small>{{ STATE[w.state] }}</small></button>
      </nav>
    </aside>
    <DiffView v-if="diff !== null" :title="work?.branch ?? ''" :text="diff" @close="diff = null" />
  </div>
</template>

<style scoped>
.dream { display: grid; flex: 1; grid-template-columns: minmax(0, 1.8fr) minmax(260px, 1fr); gap: 14px; min-height: 0; }
.steps, .card { min-height: 0; padding: 18px; overflow-y: auto; border: 1px solid var(--line); border-radius: 14px; background: var(--panel-background); -webkit-backdrop-filter: blur(var(--glass-blur)); backdrop-filter: blur(var(--glass-blur)); scrollbar-width: var(--scrollbar-width); scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track); }
p, h2 { margin: 0; }
.step { display: flex; gap: 12px; margin-bottom: 12px; font-size: 13.5px; line-height: 1.5; overflow-wrap: anywhere; }
.step span { flex: none; color: var(--accent); }
.going { color: var(--text-dim); }
.account { margin-top: 8px; padding-top: 14px; border-top: 1px solid var(--line); font-size: 13.5px; line-height: 1.55; white-space: pre-wrap; overflow-wrap: anywhere; }
.empty { max-width: 46ch; margin: 12vh auto 0; color: var(--text-dim); font-size: 13.5px; line-height: 1.55; text-align: center; }
.title { margin-bottom: 8px; color: var(--text); font-size: 17px; }
.card { display: flex; flex-direction: column; gap: 11px; }
.branch { overflow: hidden; color: var(--text-dim); font-family: 'Cascadia Mono', Consolas, ui-monospace, Menlo, monospace; font-size: 12px; text-overflow: ellipsis; white-space: nowrap; }
h2 { font-size: 18px; font-weight: 600; line-height: 1.35; overflow-wrap: anywhere; }
.state { color: var(--text-dim); font-size: 12.5px; }
.state.waiting { color: var(--good); }
.state.failed { color: var(--warn); }
.files { margin: 0; padding: 10px 0; border: solid var(--line); border-width: 1px 0; list-style: none; }
.files li { display: flex; gap: 8px; padding: 4px 0; font-size: 13px; }
.files span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.add { color: var(--good); font-weight: 500; }
.gone, .problem { color: var(--warn); font-weight: 500; }
.safe { font-size: 13px; }
.dim, small { color: var(--text-dim); font-size: 12px; }
.problem { font-size: 12.5px; }
button { padding: 10px 14px; border: 1px solid var(--line); border-radius: 10px; background: color-mix(in srgb, var(--text) 5%, transparent); color: var(--text); font-size: 13.5px; cursor: pointer; }
button:hover:not(:disabled), button:focus-visible { border-color: var(--accent); outline: none; }
button:disabled { opacity: 0.5; cursor: default; }
.main { border-color: transparent; background: var(--accent); color: #07142e; font-weight: 600; }
.quiet { border-color: transparent; background: none; color: var(--text-dim); }
.ask { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; font-size: 12.5px; }
.ask span { flex: 1 1 100%; }
.bad { border-color: var(--warn); }
.others { display: flex; flex-direction: column; gap: 2px; margin-top: auto; border-top: 1px solid var(--line); }
.others button { display: flex; justify-content: space-between; gap: 10px; overflow: hidden; text-align: left; }
label { display: flex; flex-direction: column; gap: 6px; color: var(--text-dim); font-size: 12px; }
textarea { box-sizing: border-box; width: 100%; padding: 10px 12px; border: 1px solid var(--line); border-radius: 10px; background: color-mix(in srgb, var(--text) 5%, transparent); color: var(--text); font: inherit; font-size: 13.5px; resize: vertical; }
@media (max-width: 1000px) { .dream { grid-template-columns: 1fr; overflow-y: auto; } }
</style>
