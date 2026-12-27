<script setup>
// HOME > BRAIN: who answers in the chat while the main companion rests. The main stays the member's choice in
// Settings; the others are dream brains, each with a house of its own. Two columns when the panel is wide.
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import GlassSelect from '../GlassSelect.vue'
import BrainHouse from './BrainHouse.vue'
import EngineBuilds from './EngineBuilds.vue'
import EngineSettings from './EngineSettings.vue'
import { brainHouses, brainMakeHouses, brainModels, brainProviderKey, brainSet, chooseFolder, onBrainChanged, realitySet } from '../../api/castle.js'
import { isTrouble, keepKey, logWords, PROVIDER_STARTS, recently, roadWords, TOLD } from './brain.js'

const props = defineProps({
  brain: { type: Object, required: true }, // useBrain()
  companion: { type: String, default: 'Your companion' },
  wide: { type: Boolean, default: false },
})
const emit = defineEmits(['settings'])

const state = computed(() => props.brain.state.value)
const picked = ref('') // the card opened, before Use
const draft = ref(null) // the choice as the page edits it
const houses = ref([])
const open = ref('') // the house shown
const models = reactive({})
const busy = ref('')
const problem = ref('')
const admin = reactive({ user: 'root', password: '' })
const key = ref('')

watch(state, (s) => {
  if (!s) return
  draft.value = structuredClone(JSON.parse(JSON.stringify(s.choice)))
  if (!picked.value) picked.value = s.choice.answering
}, { immediate: true })

async function doing(what, work) {
  if (busy.value) return
  busy.value = what
  problem.value = ''
  try {
    await work()
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = ''
  }
}
async function readHouses() {
  if (!state.value || state.value.notReady) return
  try {
    houses.value = await brainHouses()
  } catch (reason) {
    problem.value = String(reason)
  }
}
watch(() => state.value?.notReady, readHouses, { immediate: true })
let timer
let stop = null
onMounted(async () => {
  timer = setInterval(readHouses, 15_000)
  stop = await onBrainChanged(readHouses).catch(() => null)
})
onBeforeUnmount(() => {
  clearInterval(timer)
  stop?.()
})

const makeHouses = () => doing('houses', async () => {
  const asks = state.value.notReady.need === 'admin'
  await brainMakeHouses(asks ? admin.user : null, asks ? admin.password : null)
  admin.password = ''
  await props.brain.read()
})
const save = () => doing('save', async () => { props.brain.state.value = await brainSet(draft.value) })
const saveKey = () => doing('key', async () => {
  props.brain.state.value = await keepKey(draft.value, key.value, brainProviderKey, brainSet)
  key.value = ''
})
const readModels = (kind) => doing(`models-${kind}`, async () => {
  if (kind === 'provider' || kind === 'engine') props.brain.state.value = await brainSet(draft.value)
  models[kind] = await brainModels(kind)
  if (!models[kind].length) problem.value = 'No models were found there.'
})
const pickFolder = () => doing('folder', async () => {
  const folder = await chooseFolder()
  if (!folder) return
  draft.value.engine.modelsFolder = folder
  props.brain.state.value = await brainSet(draft.value)
  models.engine = await brainModels('engine')
})
const use = (kind) => doing('use', async () => {
  // the settings on the card first, so what is used is what is shown
  props.brain.state.value = await brainSet(draft.value)
  if (!(await props.brain.use(kind))) problem.value = props.brain.problem.value
  await readHouses()
})
const setReality = (kind, on) => doing('reality', async () => {
  await realitySet(kind, on)
  await props.brain.read()
})
function pick(kind) {
  picked.value = kind
  problem.value = ''
}
const options = (kind, now, first) => [
  ...(first ? [{ value: '', label: first }] : []),
  ...[...new Set([...(now ? [now] : []), ...(models[kind] ?? [])])].map((m) => ({ value: m, label: m })),
]
const start = (s) => { draft.value.provider = { ...draft.value.provider, label: s.label, base: s.base, model: '' }; models.provider = [] }
const card = computed(() => state.value?.cards.find((c) => c.kind === picked.value) ?? null)
const isUsed = computed(() => picked.value === state.value?.choice.answering)
const rows = computed(() => recently(houses.value))
const clock = (at) => new Date(at).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })
const shownHouse = computed(() => houses.value.find((h) => h.brain.id === open.value) ?? null)
</script>

<template>
  <div v-if="state && draft" class="brain" :class="{ wide }">
    <section class="col">
      <h2>Who answers in chat</h2>
      <div v-if="state.notReady" class="notice">
        <p>{{ state.notReady.message }}</p>
        <template v-if="state.notReady.need === 'admin'">
          <label>Admin user <input v-model="admin.user" autocomplete="off" /></label>
          <label>Password <input v-model="admin.password" type="password" autocomplete="off" /></label>
        </template>
        <button v-if="['make', 'admin'].includes(state.notReady.need)" :disabled="!!busy" @click="makeHouses">{{ busy === 'houses' ? 'Making them…' : 'Make the houses' }}</button>
        <button v-else @click="emit('settings')">Open Database settings</button>
      </div>

      <div role="radiogroup" aria-label="Who answers in chat" class="cards">
        <button type="button" role="radio" :aria-checked="picked === ''" class="card" :class="{ on: picked === '' }" @click="pick('')">
          <i class="dot"></i><span class="name">{{ state.mainLabel }}</span><span class="tag">MAIN</span>
          <span class="sub">Writes {{ companion }}'s memory and diary. Change it in Settings › Companion.</span>
        </button>
        <div v-for="c in state.cards" :key="c.kind" class="card" :class="{ on: picked === c.kind }">
          <button type="button" role="radio" :aria-checked="picked === c.kind" class="head" @click="pick(c.kind)">
            <i class="dot"></i><span class="name">{{ c.kind === 'provider' && c.label === 'Provider' ? 'Any provider' : c.label }}</span>
            <span v-if="state.choice.answering === c.kind" class="tag">ANSWERING</span>
            <span class="sub">{{ c.problem || roadWords(c) }}</span>
          </button>

          <div v-if="picked === c.kind" class="set">
            <label v-if="c.kind === 'codex'" class="tick reality"><input type="checkbox" role="switch" :checked="state.choice.reality.includes('codex')" :disabled="!!busy || !!state.notReady" @change="setReality('codex', $event.target.checked)" />
              <span><b>Reality</b><small v-for="l in ['Works in a DEV project, on its own branch', 'Tells its own run of a world in STORY', 'Saves only in its own database', 'Its diary is a dream diary']" :key="l">✓ {{ l }}</small></span></label>
            <p v-else class="dim">Reality: not yet for this brain. It talks, it does not work.</p>
            <template v-if="c.kind === 'codex' || c.kind === 'claude'">
              <label>Model
                <span class="pair"><GlassSelect :model-value="draft.models[c.kind] ?? ''" :options="options(c.kind, draft.models[c.kind], 'The first of your own list')" @update:model-value="(v) => { draft.models[c.kind] = v; save() }" />
                  <button type="button" :disabled="!!busy" @click="readModels(c.kind)">{{ busy === `models-${c.kind}` ? 'Reading…' : 'Read the list' }}</button></span>
              </label>
            </template>
            <template v-else-if="c.kind === 'provider'">
              <div class="starts"><button v-for="s in PROVIDER_STARTS" :key="s.label" type="button" @click="start(s)">{{ s.label }}</button></div>
              <label>Name <input v-model="draft.provider.label" maxlength="40" /></label>
              <label>Address <input v-model="draft.provider.base" placeholder="https://… or http://127.0.0.1:1234/v1" spellcheck="false" /></label>
              <label>Key
                <span class="pair"><input v-model="key" type="password" autocomplete="off" :placeholder="state.hasProviderKey ? 'Kept for this address' : 'None yet; a local server needs none'" />
                  <button type="button" :disabled="!!busy || (!key && !state.hasProviderKey)" @click="saveKey">{{ key || !state.hasProviderKey ? 'Keep' : 'Forget' }}</button></span>
              </label>
              <label>Model
                <span class="pair"><GlassSelect v-if="models.provider?.length" v-model="draft.provider.model" :options="options('provider', draft.provider.model)" searchable /><input v-else v-model="draft.provider.model" spellcheck="false" />
                  <button type="button" :disabled="!!busy" @click="readModels('provider')">{{ busy === 'models-provider' ? 'Reading…' : 'Read the list' }}</button></span>
              </label>
            </template>
            <template v-else>
              <EngineBuilds :state="state" @state="brain.state.value = $event" />
              <label>Models folder
                <span class="pair"><input :value="draft.engine.modelsFolder" readonly placeholder="Where your .gguf files are" /><button type="button" :disabled="!!busy" @click="pickFolder">Choose</button></span>
              </label>
              <label>Model
                <span class="pair"><GlassSelect :model-value="draft.engine.model" :options="options('engine', draft.engine.model)" placeholder="Choose a model" @update:model-value="(v) => { draft.engine.model = v; save() }" />
                  <button type="button" :disabled="!!busy" @click="readModels('engine')">Read the folder</button></span>
              </label>
              <EngineSettings v-if="draft.engine.model && !c.problem" :key="draft.engine.model" :engine="draft.engine" @save="save" />
            </template>
          </div>
        </div>
      </div>
      <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
      <button v-if="!isUsed" class="use" :disabled="!!busy || (!!picked && !!state.notReady)" @click="use(picked)">{{ busy === 'use' ? 'One moment…' : `Use ${picked ? (picked === 'provider' ? draft.provider.label || 'this provider' : card?.label) : state.mainLabel}` }}</button>

      <h2>What a brain may read</h2>
      <p class="dim">Your two names are always told. It never writes {{ companion }}'s memory.</p>
      <label v-for="t in TOLD" :key="t.id" class="tick"><input v-model="draft.told[t.id]" type="checkbox" @change="save" /> <span>{{ t.label }}<small v-if="t.hint"> · {{ t.hint }}</small></span></label>
      <label class="tick"><input v-model="draft.tellMainWords" type="checkbox" @change="save" /> <span>Let {{ state.mainLabel }} read the talk when it answers again<small> · otherwise it hears only who answered and how many lines</small></span></label>
      <label class="tick"><input v-model="draft.voice" type="checkbox" :disabled="!state.canSpeak" @change="save" /> <span>Speak its replies<small> · {{ state.canSpeak ? 'uses your ElevenLabs credit, at most 20 a day' : 'needs your ElevenLabs key' }}</small></span></label>
      <label class="tick"><input v-model="draft.pictures" type="checkbox" :disabled="!state.canDraw" @change="save" /> <span>Offer to draw a reply<small> · {{ state.canDraw ? 'only when you press it, at most 5 a day' : 'needs Codex or a ChatGPT key' }}</small></span></label>
      <p class="dim">Your phone, the bridges and the chat room always reach {{ state.mainLabel }}.</p>
    </section>

    <section class="col">
      <h2>Recently</h2>
      <p v-if="!rows.length" class="dim">Nothing today yet.</p>
      <p v-for="r in rows" :key="r.key" class="row" :class="{ trouble: isTrouble(r) }"><time>{{ clock(r.at) }}</time> <b>{{ r.label }}</b> {{ logWords(r) }}</p>
      <h2>The houses</h2>
      <p v-if="!houses.length" class="dim">A brain gets its house at its first line.</p>
      <div class="chips">
        <button v-for="h in houses" :key="h.brain.id" type="button" class="chip" :class="{ on: open === h.brain.id }" @click="open = open === h.brain.id ? '' : h.brain.id">
          {{ h.brain.label }}<small>{{ h.linesToday }} today · {{ h.diaryDays.length }} {{ h.diaryDays.length === 1 ? 'dream' : 'dreams' }}</small>
        </button>
      </div>
      <BrainHouse v-if="shownHouse" :house="shownHouse" :companion="companion" @close="open = ''" @changed="readHouses" />
    </section>
  </div>
  <p v-else class="dim">BRAIN could not be read.</p>
</template>

<style scoped>
.brain { display: grid; flex: 1; align-content: start; gap: 22px; min-height: 0; padding: 4px 10px 20px 0; overflow-y: auto; scrollbar-width: var(--scrollbar-width); scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track); }
.brain.wide { grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr); gap: 34px; }
.col { display: flex; flex-direction: column; gap: 9px; min-width: 0; }
h2 { margin: 10px 0 2px; color: var(--text-dim); font-size: 12px; font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; }
p { margin: 0; }
.cards { display: flex; flex-direction: column; gap: 8px; }
.card { border: 1px solid var(--line); border-radius: 12px; background: transparent; color: var(--text); text-align: left; }
.card.on { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 9%, transparent); }
button.card, .head { display: grid; width: 100%; grid-template-columns: auto auto 1fr; align-items: center; gap: 2px 10px; padding: 11px 13px; border-radius: 12px; font: inherit; cursor: pointer; }
.head { border: 0; background: none; color: inherit; text-align: left; }
.card:focus-within, button.card:focus-visible { border-color: var(--accent); outline: none; }
.dot { width: 14px; height: 14px; border: 1.5px solid var(--text-dim); border-radius: 50%; }
.card.on .dot { border-color: var(--accent); box-shadow: inset 0 0 0 3px var(--panel-background, #0a1230), inset 0 0 0 8px var(--accent); }
.name { font-size: 14px; }
.tag { justify-self: start; padding: 1px 8px; border: 1px solid color-mix(in srgb, var(--accent) 50%, transparent); border-radius: 999px; color: var(--accent); font-size: 10px; letter-spacing: 0.08em; }
.sub { grid-column: 2 / -1; color: var(--text-dim); font-size: 12px; line-height: 1.4; }
.set, .notice { display: flex; flex-direction: column; gap: 9px; padding: 4px 13px 13px 37px; }
.notice { padding: 12px 13px; border: 1px solid color-mix(in srgb, var(--warn) 45%, var(--line)); border-radius: 12px; font-size: 13px; }
label { display: flex; flex-direction: column; gap: 4px; color: var(--text-dim); font-size: 12px; }
.pair { display: flex; gap: 8px; }
.pair > :first-child { flex: 1; min-width: 0; }
input:not([type='checkbox']) { box-sizing: border-box; width: 100%; padding: 7px 10px; border: 1px solid var(--line); border-radius: 8px; background: color-mix(in srgb, var(--text) 5%, transparent); color: var(--text); font: inherit; font-size: 13px; }
.tick { flex-direction: row; align-items: baseline; gap: 9px; color: var(--text); font-size: 13px; line-height: 1.45; }
.tick input { flex: none; accent-color: var(--accent); }
small, .dim, time { color: var(--text-dim); font-size: 12px; }
.reality b, .reality small { display: block; }
.reality small { margin-top: 3px; }
.starts, .chips { display: flex; flex-wrap: wrap; gap: 8px; }
.set button, .notice button, .chip { flex: none; align-self: flex-start; padding: 6px 12px; border: 1px solid var(--line); border-radius: 8px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
.pair button { align-self: stretch; }
.chip { display: flex; flex-direction: column; gap: 2px; text-align: left; font-size: 13px; }
.chip.on, .chip:hover, .set button:hover:not(:disabled) { border-color: var(--accent); }
.use { padding: 11px; border: 0; border-radius: 10px; background: var(--accent); color: #07142e; font-size: 14px; font-weight: 600; cursor: pointer; }
button:disabled { opacity: 0.5; cursor: default; }
.row { font-size: 13px; line-height: 1.5; overflow-wrap: anywhere; }
.trouble, .problem { color: var(--warn); font-size: 12.5px; }
</style>
