<script setup>
// A pack's room (Knowledge as Currency, the loader): the pack is checked before it starts
// (packs.rs: its fingerprint and every file), then shown in a sealed frame - `sandbox="allow-scripts"`
// with no same-origin, so it has no Tauri, no access to Castle's page and, by its address's own
// rules, no network. It can only ask through this bridge, and each ask is answered only when its
// permission says so (permissions.js). Its words are data: nothing it sends reaches the companion.
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import { packVerify } from '../api/castle.js'
import { report } from '../components/problems.js'
import { isAsk, makerReport, packAddress, picturesIn, resolveAsk } from './permissions.js'

const emit = defineEmits(['open', 'badge'])
const props = defineProps({
  id: { type: String, required: true },
  active: { type: Boolean, default: true }, // the room is shown: drops go to it only then
  orb: { type: String, default: '' }, // the HOME orb that opened this room: the pack hears it as an `orb` event
  colours: { type: Object, default: null }, // the theme's orb colours { ring, glow }: the pack hears them as a `theme` event
})

const frame = ref(null)
const manifest = ref(null)
const problem = ref('')
const address = ref('')
// what Castle handed this pack in this visit: the only pictures it may show or open, the only files it may pass on
const ctx = { pictures: new Set(), dropped: new Set(), pack: props.id, orbs: new Set() }
let stopDrop = null

function answer(id, ok, value) {
  frame.value?.contentWindow?.postMessage({ castlePack: 1, id, ok, value }, '*')
}

function tell(event, value) {
  frame.value?.contentWindow?.postMessage({ castlePack: 1, event, value }, '*')
}

async function onMessage(e) {
  // only this room's own frame is heard; anything else, or any malformed message, is ignored
  if (!frame.value || e.source !== frame.value.contentWindow || !isAsk(e.data) || !manifest.value) return
  const { id, op, args } = e.data
  const plan = resolveAsk(manifest.value.permissions, op, args, ctx)
  if (plan.error) {
    console.warn(`[Castle] pack ${props.id} asked for ${op}: refused`)
    return answer(id, false, plan.error)
  }
  try {
    if (plan.local === 'url') return answer(id, true, convertFileSrc(plan.args.path))
    if (plan.local === 'confirm-read') {
      // Castle asks the member in its own window; only a yes reads the book
      const yes = await askRead(plan.args.title)
      if (!yes) return answer(id, false, 'Not allowed.')
      return answer(id, true, await invoke('pack_library_read', { pack: plan.args.pack, title: plan.args.title }))
    }
    if (plan.local === 'badge') {
      emit('badge', plan.args)
      return answer(id, true, null)
    }
    if (plan.local === 'open-room') {
      emit('open', plan.args.room)
      return answer(id, true, null)
    }
    const value = await invoke(plan.command, plan.args)
    picturesIn(value, ctx.pictures)
    answer(id, true, value)
  } catch (err) {
    answer(id, false, String(err?.message ?? err))
  }
}

async function start() {
  problem.value = ''
  manifest.value = null
  address.value = ''
  try {
    manifest.value = await packVerify(props.id)
    ctx.pack = props.id
    ctx.orbs = new Set((manifest.value?.home?.orbs ?? []).map((o) => o.id))
    address.value = packAddress(props.id)
  } catch (e) {
    problem.value = String(e?.message ?? e)
    // a pack that will not start is reported with Castle's own words for why, never the pack's data
    report('pack', problem.value, props.id)
  }
}

// when Castle cannot put it right without changing the pack: a report its member may send the maker
const copied = ref(false)
async function copyReport() {
  const text = makerReport({ id: props.id, name: manifest.value?.name, problem: problem.value })
  try {
    await navigator.clipboard.writeText(text)
    copied.value = true
  } catch {
    copied.value = false
  }
}

function onDragDrop(event) {
  if (!props.active || !manifest.value?.permissions.includes('files.drop')) return
  const drop = event.payload
  if (drop.type === 'drop') {
    for (const p of drop.paths ?? []) ctx.dropped.add(p)
    tell('drop', { paths: drop.paths ?? [] })
  } else tell(`drop.${drop.type}`, null)
}

watch(() => props.id, start)
// the pack hears which HOME orb opened it, when its page is ready and whenever another orb opens it
// the confirm before a pack reads a book (library.book): Castle's own words, his answer
const asking = ref(null) // { title, resolve }
function askRead(title) {
  return new Promise((resolve) => {
    asking.value = { title, resolve }
  })
}
function answerRead(yes) {
  asking.value?.resolve(yes)
  asking.value = null
}
let woke = false
function tellOrb() {
  // the first load in this visit: the pack hears Castle just opened (a schedule may catch up)
  if (!woke) {
    woke = true
    tell('wake', { at: Date.now() })
  }
  if (props.colours) tell('theme', { ring: props.colours.ring ?? null, glow: props.colours.glow ?? null })
  if (props.orb) tell('orb', { id: props.orb })
}
watch(() => props.orb, tellOrb)
watch(() => props.colours, tellOrb, { deep: true })
onMounted(async () => {
  window.addEventListener('message', onMessage)
  await start()
  stopDrop = await getCurrentWebview().onDragDropEvent(onDragDrop)
})
onBeforeUnmount(() => {
  window.removeEventListener('message', onMessage)
  stopDrop?.()
})
</script>

<template>
  <div class="pack-room">
    <iframe v-if="address" ref="frame" :src="address" @load="tellOrb" :title="manifest?.name ?? 'Pack'" sandbox="allow-scripts" referrerpolicy="no-referrer"></iframe>
    <div v-else-if="problem" class="pack-problem" role="alert">
      <strong>{{ manifest?.name ?? id }} will not open</strong>
      <p>{{ problem }}</p>
      <p class="pack-actions">
        <button @click="start">Check again</button>
        <button @click="copyReport">{{ copied ? 'Copied - send it to its maker' : 'Copy a report for its maker' }}</button>
      </p>
    </div>
    <p v-else class="pack-wait">Checking the pack…</p>
    <div v-if="asking" class="pack-ask" role="alertdialog" aria-label="A pack asks to read a book">
      <div class="pack-ask-card">
        <strong>Let {{ manifest?.name ?? id }} read "{{ asking.title }}"?</strong>
        <p>Its words go only to your own companion, for this one analysis.</p>
        <p class="pack-actions">
          <button class="primary" @click="answerRead(true)">Read it</button>
          <button @click="answerRead(false)">No</button>
        </p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.pack-ask {
  position: absolute;
  inset: 0;
  z-index: 3;
  display: grid;
  place-items: center;
  background: rgba(0, 0, 0, 0.45);
}
.pack-ask-card {
  max-width: 420px;
  padding: 18px 20px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: var(--panel-background);
}
.pack-room {
  position: absolute;
  inset: 0;
}
iframe {
  width: 100%;
  height: 100%;
  border: 0;
  background: transparent;
}
.pack-problem {
  position: absolute;
  left: 50%;
  top: 40%;
  max-width: 460px;
  padding: 18px 22px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background: var(--panel-background);
  transform: translate(-50%, -50%);
}
.pack-problem p {
  color: var(--text-dim);
  font-size: 13px;
}
.pack-actions {
  display: flex;
  gap: 8px;
}
.pack-problem button {
  padding: 6px 14px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: none;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
.pack-wait {
  margin: 24px;
  color: var(--text-dim);
}
</style>
