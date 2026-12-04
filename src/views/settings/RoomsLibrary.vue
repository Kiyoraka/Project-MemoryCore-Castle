<script setup>
// Settings > Rooms > Library (his redesign, Nov 28 2026; the look he chose: game-library-2): every room
// in a list on the left, the chosen one in a panel on the right. Every room but the house (HOME, APPS)
// can be removed (his word, Nov 30 2026): the popup lists first what needs it and goes too, what keeps
// working with less and the downloads deleted; a removed room waits under Available with Add back, and
// the member's things in it stay. A pack that holds the member's records stays locked.
import { computed, onMounted, ref, watch } from 'vue'
import RoomRemoveModal from '../../components/RoomRemoveModal.vue'
import { entitlementNow, packDependents, roomAddition, roomRemoval, roomsSet } from '../../api/castle.js'
import { userType } from '../../components/usertype.js'
import { NEVER } from '../../packs/permissions.js'
import { STAYS_LINE, additionWords, badgeOf, closedWords, canRemove, confirmedIds, downAction, entriesFor, focusRooms, isRemovedRoom, libraryEntries, needWords, removalWords, removeWarnings, sizeWords } from './roomslibrary.js'

const props = defineProps({
  builtIn: { type: Array, default: () => [] }, // Castle's rooms with a switch: [{ id, label, line, tip }]
  packs: { type: Array, default: () => [] },
  rooms: { type: Object, default: () => ({}) }, // settings.rooms: id -> on
  locked: { type: Boolean, default: false },
  dev: { type: Boolean, default: false },
  note: { type: String, default: '' },
  permissionWords: { type: Function, default: () => '' },
  carried: { type: Array, default: () => [] }, // the rooms Castle carries (packs_carried)
  installing: { type: String, default: '' }, // the id being installed now
})
const emit = defineEmits(['rooms-changed', 'remove', 'clear', 'install', 'install-carried', 'install-shelf', 'research-shelf'])

const TABS = [
  { id: 'installed', label: 'Installed' },
  { id: 'available', label: 'Available' },
  { id: 'updates', label: 'Updates' },
]
const tab = ref('installed')
const entries = computed(() => libraryEntries(props.builtIn, props.packs, props.rooms))
const shown = computed(() => entriesFor(tab.value, entries.value, props.carried))
const updates = computed(() => entriesFor('updates', entries.value, props.carried).length)
// the rooms this member's type does not open (entitlement.rs): said on the room, its Add greyed
const gate = ref({ closed: [], list: null })
onMounted(async () => {
  try { gate.value = await entitlementNow() } catch {}
})
const isClosed = (id) => (gate.value.closed ?? []).includes(id)
const chosenKey = ref('')
const chosen = computed(() => shown.value.find((e) => e.key === chosenKey.value) ?? shown.value[0] ?? null)
const badge = computed(() => badgeOf(chosen.value))

// Remove: the data choice first, then a second ask when its data goes too; the rooms that lean on it named
const asking = ref(false)
const removeData = ref(false)
const sure = ref(false)
const warnings = ref([])
watch(chosen, () => {
  asking.value = false
  removeData.value = false
  sure.value = false
  warnings.value = []
})
async function askRemove() {
  const e = chosen.value
  warnings.value = removeWarnings(await packDependents(e.id).catch(() => null), e.label)
  asking.value = true
}
function confirmRemove() {
  if (removeData.value && !sure.value) {
    sure.value = true
    return
  }
  emit('remove', chosen.value.id, removeData.value)
  asking.value = false
}

// A built-in room's Remove and Add back, and Focus on development: one popup that shows the whole
// effect first (rooms.rs), then rooms_set with exactly what the member saw.
const labels = computed(() => Object.fromEntries([...props.builtIn.map((r) => [r.id, r.label]), ...props.packs.map((p) => [p.id, p.room?.label || p.name])]))
const labelOf = (id) => labels.value[id] ?? String(id).toUpperCase()
const popup = ref(null) // { words, steps: [{ room, installed, effect }] }
const popupBusy = ref(false)
const popupProblem = ref('')
async function openPopup(rooms, installed) {
  popupProblem.value = ''
  try {
    const steps = []
    for (const room of rooms) steps.push({ room, installed, effect: await (installed ? roomAddition(room) : roomRemoval(room)) })
    const effect = steps.length === 1 ? steps[0].effect : { room: '', goes: steps.flatMap((s) => [{ id: s.room, pack: false, label: labelOf(s.room), because: '' }, ...s.effect.goes]), uses: steps.flatMap((s) => s.effect.uses), downloads: steps.flatMap((s) => s.effect.downloads) }
    let words = installed ? additionWords(effect, labelOf) : removalWords(effect, labelOf)
    if (steps.length > 1) {
      const gone = steps.flatMap((s) => [labelOf(s.room), ...s.effect.goes.map((t) => (t.pack ? `${t.label} (pack)` : labelOf(t.id)))])
      const goneIds = new Set(steps.flatMap((s) => [s.room, ...s.effect.goes.map((t) => t.id)]))
      const uses = [...new Set(steps.flatMap((s) => s.effect.uses).filter((t) => !goneIds.has(t.id)).map((t) => `${labelOf(t.id)} uses ${labelOf(t.because)}. It keeps working, with less.`))]
      words = { ...words, title: 'Focus on development?', goesTitle: 'Removed', goes: [...new Set(gone)], uses, button: `Remove ${new Set(gone).size} rooms` }
    }
    if (installed && steps.length === 1 && !steps[0].effect.goes.length) return run(steps)
    popup.value = { words, steps }
  } catch (reason) {
    popupProblem.value = String(reason)
  }
}
async function run(steps) {
  popupBusy.value = true
  popupProblem.value = ''
  try {
    let rooms = null
    for (const s of steps) {
      const out = await roomsSet(s.room, s.installed, confirmedIds(s.effect))
      if (!out.done) {
        // the list changed since the popup showed it: show the new one, change nothing
        s.effect = out.effect
        popup.value = { words: s.installed ? additionWords(out.effect, labelOf) : removalWords(out.effect, labelOf), steps: [s] }
        popupProblem.value = 'Something changed since this was shown. Here is the list as it is now.'
        return
      }
      rooms = out.rooms
    }
    if (rooms) emit('rooms-changed', rooms)
    popup.value = null
  } catch (reason) {
    popupProblem.value = String(reason)
  } finally {
    popupBusy.value = false
  }
}
const focusList = computed(() => focusRooms(props.builtIn, props.rooms))

const initial = (label) => String(label ?? '?').trim().charAt(0)

// a room that can come down: from the shelf (install, or research for points first) or the carried folder
function get(entry) {
  const a = downAction(entry.pack, entry.update)
  if (a.act === 'none') return
  if (entry.pack.source !== 'shelf') return emit('install-carried', entry.id)
  emit(a.act === 'research' ? 'research-shelf' : 'install-shelf', entry.id)
}
</script>

<template>
  <div class="library">
    <div class="lib-tabs" role="tablist" aria-label="Which rooms">
      <button v-for="t in TABS" :key="t.id" role="tab" :aria-selected="tab === t.id" :class="{ on: tab === t.id }" @click="tab = t.id">{{ t.label }}<span v-if="t.id === 'updates' && updates" class="lib-count">{{ updates }}</span></button>
      <span class="spacer"></span>
      <button v-if="tab === 'installed' && focusList.length" class="lib-quiet" :disabled="locked" title="Keep DEV and PROJECTS; remove every other room. Any room can be added back." @click="openPopup(focusList, false)">Focus on development</button>
      <button v-if="dev && tab === 'installed'" class="lib-install" @click="emit('install')">Install from a folder</button>
    </div>

    <div v-if="!shown.length" class="lib-empty">
      {{ tab === 'available' ? 'Every room Castle carries is installed. New rooms arrive with the Portfolio\'s shelf.' : 'Every room is up to date.' }}
    </div>
    <div v-else class="lib-body">
      <ul class="lib-list" aria-label="Rooms">
        <li v-for="e in shown" :id="e.kind === 'builtin' ? `room-${e.id}` : e.kind === 'pack' ? `pack-${e.id}` : undefined" :key="e.key">
          <button class="lib-row" :class="{ chosen: chosen?.key === e.key, off: e.shown === false }" @click="chosenKey = e.key">
            <span class="lib-icon" :class="badgeOf(e).tone">{{ initial(e.label) }}</span>
            <span class="lib-name">{{ e.label }}</span>
            <span v-if="badgeOf(e).tone === 'locked'" class="lib-pill locked">Locked</span>
            <span v-else-if="badgeOf(e).tone === 'sealed'" class="lib-seal" title="Sealed by Kiyo">★</span>
            <span v-else-if="isRemovedRoom(e)" class="lib-pill">Removed</span>
            <span v-else-if="badgeOf(e).tone === 'problem'" class="lib-pill problem">!</span>
          </button>
        </li>
      </ul>

      <section v-if="chosen" class="lib-panel" aria-live="polite">
        <div class="lib-banner" :class="badge.tone"><span>{{ initial(chosen.label) }}</span></div>
        <div class="lib-title">
          <h3>{{ chosen.label }}</h3>
          <span v-if="badge.text" class="lib-badge" :class="badge.tone">{{ badge.tone === 'sealed' ? '★ ' : badge.tone === 'locked' ? '🔒 ' : '' }}{{ badge.text }}</span>
        </div>
        <p v-if="chosen.line" class="lib-line">{{ chosen.line }}</p>

        <dl v-if="chosen.pack" class="lib-facts">
          <div><dt>Version</dt><dd>{{ chosen.update ? `${chosen.pack.installed} → ${chosen.pack.version}` : chosen.pack.version || '-' }}</dd></div>
          <div><dt>Size</dt><dd>{{ sizeWords(chosen.pack.size) || '-' }}</dd></div>
          <div><dt>Maker</dt><dd>{{ chosen.pack.maker || '-' }}</dd></div>
        </dl>
        <p v-if="chosen.pack?.permissions?.length" class="lib-line">May {{ permissionWords(chosen.pack.permissions) }}.</p>
        <p v-if="chosen.pack" class="lib-line">No pack may ever {{ NEVER.join(', ') }}.</p>
        <div v-if="chosen.pack && (chosen.pack.needs.length || chosen.pack.uses.length)" class="lib-needs">
          <span class="lib-label">Needs</span>
          <span v-for="(n, i) in chosen.pack.needs" :key="`n${i}`" class="lib-chip">{{ needWords(n) }}</span>
          <span v-for="u in chosen.pack.uses" :key="`u${u}`" class="lib-chip soft" :title="'Works without it, with less'">Uses: {{ u }}</span>
        </div>
        <p v-if="chosen.pack && !chosen.pack.ok" class="lib-problem" role="alert">{{ chosen.pack.problem }}</p>

        <div class="lib-actions">
          <template v-if="chosen.kind === 'builtin'">
            <button v-if="canRemove(chosen)" class="lib-remove" :disabled="locked" @click="openPopup([chosen.id], false)">Remove</button>
            <button v-else class="lib-get" :disabled="locked || isClosed(chosen.id)" @click="openPopup([chosen.id], true)">Add back</button>
            <span v-if="isClosed(chosen.id)" class="lib-line">{{ closedWords(userType, gate.list === 'traveller') }}</span>
            <span class="lib-line">{{ STAYS_LINE }}</span>
          </template>
          <template v-if="chosen.kind === 'carried'">
            <button class="lib-get" :disabled="!!installing || downAction(chosen.pack, chosen.update).act === 'none'" @click="get(chosen)">{{ installing === chosen.id ? 'Installing…' : downAction(chosen.pack, chosen.update).label }}</button>
            <span v-if="downAction(chosen.pack, chosen.update).why" class="lib-line">{{ downAction(chosen.pack, chosen.update).why }}</span>
          </template>
          <template v-if="chosen.kind === 'pack'">
            <button v-if="chosen.pack.ok" class="lib-quiet" @click="emit('clear', chosen.id)">Clear its settings</button>
            <button v-if="canRemove(chosen) && !asking" class="lib-remove" @click="askRemove">Remove</button>
            <span v-if="!canRemove(chosen)" class="lib-line">It holds your data, so it stays. Your records are kept safe.</span>
          </template>
        </div>

        <div v-if="asking" class="lib-ask" role="group" aria-label="Remove">
          <p v-for="w in warnings" :key="w" class="lib-warn">{{ w }}</p>
          <label><input v-model="removeData" type="radio" :value="false" /> Keep my data</label>
          <label><input v-model="removeData" type="radio" :value="true" /> Remove its data too</label>
          <p v-if="sure" class="lib-warn">Its saved settings are deleted for good. Remove {{ chosen.label }}?</p>
          <div class="lib-ask-buttons">
            <button class="lib-remove" @click="confirmRemove">{{ sure ? 'Yes, remove' : 'Remove' }}</button>
            <button class="lib-quiet" @click="asking = false">Keep it</button>
          </div>
        </div>
        <p v-if="popupProblem && !popup" class="lib-problem" role="alert">{{ popupProblem }}</p>
        <slot name="extra" :entry="chosen" />
        <p v-if="note" class="lib-line" role="status">{{ note }}</p>
      </section>
    </div>
    <RoomRemoveModal v-if="popup" :words="popup.words" :busy="popupBusy" :problem="popupProblem" @cancel="popup = null" @confirm="run(popup.steps)" />
  </div>
</template>

<style scoped>
.library {
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.lib-tabs {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px;
  border: 1px solid var(--line);
  border-radius: 12px;
  width: fit-content;
  min-width: 100%;
}
.lib-tabs button {
  padding: 6px 16px;
  border: 0;
  border-radius: 9px;
  background: none;
  color: var(--text-dim);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
}
.lib-tabs button.on {
  background: color-mix(in srgb, var(--accent) 28%, transparent);
  color: var(--text);
}
.spacer {
  flex: 1;
}
.lib-tabs .lib-install {
  border: 1px dashed var(--line);
}
.lib-empty {
  padding: 28px;
  border: 1px solid var(--line);
  border-radius: 14px;
  color: var(--text-dim);
  text-align: center;
}
.lib-body {
  display: grid;
  grid-template-columns: minmax(200px, 0.8fr) minmax(0, 1.4fr);
  gap: 14px;
  align-items: start;
}
.lib-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 62vh;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  list-style: none;
}
.lib-row {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: color-mix(in srgb, var(--bg, #0b1020) 55%, transparent);
  color: var(--text);
  font: inherit;
  text-align: left;
  cursor: pointer;
}
.lib-row:hover {
  background: var(--hover);
}
.lib-row.chosen {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 22%, transparent);
  box-shadow: 0 0 14px color-mix(in srgb, var(--accent) 30%, transparent);
}
.lib-row.off .lib-name {
  opacity: 0.6;
}
.lib-icon {
  display: grid;
  place-items: center;
  flex: none;
  width: 34px;
  height: 34px;
  border: 1px solid color-mix(in srgb, #f2c14e 60%, transparent);
  border-radius: 50%;
  color: #f2c14e;
  font-weight: 700;
}
.lib-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  letter-spacing: 0.04em;
}
.lib-pill {
  padding: 2px 8px;
  border: 1px solid var(--line);
  border-radius: 99px;
  color: var(--text-dim);
  font-size: 11px;
}
.lib-pill.locked {
  border-color: #c9a227;
  color: #f2c14e;
}
.lib-pill.problem {
  border-color: #e0605f;
  color: #ff8a8a;
}
.lib-seal {
  color: #f2c14e;
}
.lib-panel {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 16px;
  background: color-mix(in srgb, var(--bg, #0b1020) 60%, transparent);
}
.lib-banner {
  display: grid;
  place-items: center;
  height: 150px;
  border-radius: 12px;
  background:
    radial-gradient(circle at 50% 120%, rgba(242, 193, 78, 0.35), transparent 60%),
    radial-gradient(circle at 20% 20%, rgba(150, 110, 255, 0.35), transparent 55%),
    #0a0f2a;
  color: #f7d98a;
  font-size: 64px;
  font-weight: 700;
  text-shadow: 0 0 24px rgba(242, 193, 78, 0.7);
}
.lib-title {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}
.lib-title h3 {
  margin: 0;
  font-size: 22px;
  letter-spacing: 0.04em;
}
.lib-badge {
  padding: 4px 12px;
  border: 1px solid var(--line);
  border-radius: 99px;
  color: var(--text-dim);
  font-size: 12px;
}
.lib-badge.sealed,
.lib-badge.locked {
  border-color: #c9a227;
  color: #f2c14e;
}
.lib-badge.ruler {
  border-color: color-mix(in srgb, var(--accent) 60%, transparent);
  color: var(--text);
}
.lib-badge.unsealed {
  border-style: dashed;
}
.lib-badge.problem {
  border-color: #e0605f;
  color: #ff8a8a;
}
.lib-line {
  margin: 0;
  color: var(--text-dim);
  font-size: 13px;
}
.lib-facts {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 10px;
  margin: 0;
  padding: 10px 0;
  border-top: 1px solid var(--line);
  border-bottom: 1px solid var(--line);
}
.lib-facts dt {
  color: var(--text-dim);
  font-size: 12px;
}
.lib-facts dd {
  margin: 2px 0 0;
}
.lib-needs {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.lib-label {
  color: var(--text-dim);
  font-size: 12px;
}
.lib-chip {
  padding: 4px 12px;
  border: 1px solid color-mix(in srgb, var(--accent) 50%, var(--line));
  border-radius: 99px;
  font-size: 12px;
}
.lib-chip.soft {
  border-style: dashed;
}
.lib-problem {
  margin: 0;
  color: #ff8a8a;
  font-size: 13px;
}
.lib-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
}
.lib-remove {
  padding: 8px 22px;
  border: 1px solid #c9a227;
  border-radius: 10px;
  background: none;
  color: #f2c14e;
  font: inherit;
  cursor: pointer;
}
.lib-get {
  padding: 8px 26px;
  border: 1px solid #f2c14e;
  border-radius: 10px;
  background: linear-gradient(180deg, #e4b04a, #a8771f);
  color: #1d1300;
  font: inherit;
  font-weight: 700;
  cursor: pointer;
}
.lib-get:disabled {
  filter: grayscale(0.6) brightness(0.8);
  cursor: default;
}
.lib-count {
  margin-left: 6px;
  padding: 0 6px;
  border-radius: 99px;
  background: #f2c14e;
  color: #1d1300;
  font-size: 11px;
  font-weight: 700;
}
.lib-quiet {
  padding: 8px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: none;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
.lib-ask {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px;
  border: 1px solid color-mix(in srgb, var(--accent) 50%, var(--line));
  border-radius: 12px;
}
.lib-ask label {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
}
.lib-warn {
  margin: 0;
  color: #f2c14e;
  font-size: 13px;
}
.lib-ask-buttons {
  display: flex;
  gap: 8px;
}
@container (max-width: 640px) {
  .lib-body {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
