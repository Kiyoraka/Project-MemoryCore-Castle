<script setup>
// PROFILE's decrees card, above the heart: the member's own standing rules for the companion
// (decrees.rs). Only the member writes, changes or lifts one, here; the companion reads them and
// wakes with them above everything else, in every room and every Claude Code tab. A decree is never deleted: it is
// lifted (kept, no longer binding) and can bind again.
import { computed, ref, watch } from 'vue'
import { dbDecrees, dbDecreeSave, dbDecreeStatus } from '../../api/castle.js'
import HelpTip from '../../components/HelpTip.vue'
import { decreeDayOk, decreeLists, decreeNote, decreeWords, DECREES_MAX, DECREE_WORDS_MAX } from './profile.js'

const props = defineProps({
  companion: { type: String, default: 'Your companion' },
  // goes up when PROFILE reads its rows again
  stamp: { type: Number, default: 0 },
})

const decrees = ref([])
const problem = ref('')
const busy = ref(false)
const editing = ref(null) // { number|null, words, reason, saidOn }
const liftAsked = ref(null) // the number whose Lift was pressed once

const lists = computed(() => decreeLists(decrees.value))
const full = computed(() => lists.value.binding.length >= DECREES_MAX)
const canSave = computed(() => !!editing.value && !!decreeWords(editing.value.words) && decreeDayOk(editing.value.saidOn) && !busy.value)

async function load() {
  try {
    decrees.value = await dbDecrees()
    problem.value = ''
  } catch (reason) {
    problem.value = String(reason?.message ?? reason)
  }
}

function startNew() {
  liftAsked.value = null
  editing.value = { number: null, words: '', reason: '', saidOn: new Date().toISOString().slice(0, 10) }
}

function startEdit(d) {
  liftAsked.value = null
  editing.value = { number: d.number, words: d.words, reason: d.reason ?? '', saidOn: d.saidOn ?? '' }
}

async function save() {
  if (!canSave.value) return
  busy.value = true
  try {
    const e = editing.value
    await dbDecreeSave({ words: decreeWords(e.words), reason: e.reason, saidOn: e.saidOn.trim() }, e.number)
    editing.value = null
    await load()
  } catch (reason) {
    problem.value = String(reason?.message ?? reason)
  } finally {
    busy.value = false
  }
}

async function setBinding(d, bind) {
  if (!bind && liftAsked.value !== d.number) {
    liftAsked.value = d.number
    return
  }
  busy.value = true
  liftAsked.value = null
  try {
    await dbDecreeStatus(d.number, bind)
    await load()
  } catch (reason) {
    problem.value = String(reason?.message ?? reason)
  } finally {
    busy.value = false
  }
}

watch(() => props.stamp, load, { immediate: true })
</script>

<template>
  <section class="decrees" :aria-label="`Your decrees for ${props.companion}`">
    <p class="title has-tip">
      Your decrees
      <HelpTip block :text="`Your own standing rules for ${props.companion}. They are read first, above everything else, every time ${props.companion} wakes: at home, in every room and in every DEV tab with Claude Code (a DEV tab with another app does not get them). Only you write, change or lift one, here. A lifted decree is kept and can bind again.`" />
    </p>
    <p v-if="!lists.binding.length && !editing" class="empty">No decree yet. Write one when there is something {{ props.companion }} must always do or never do, whatever else says otherwise.</p>
    <ol v-if="lists.binding.length" class="list">
      <li v-for="d in lists.binding" :key="d.number">
        <span class="no">{{ d.number }}</span>
        <div class="text">
          <span class="words">{{ d.words }}</span>
          <span v-if="d.reason" class="reason">{{ d.reason }}</span>
          <span v-if="decreeNote(d)" class="note">{{ decreeNote(d) }}</span>
        </div>
        <div class="acts">
          <button type="button" :disabled="busy" @click="startEdit(d)">Edit</button>
          <button type="button" :class="{ danger: liftAsked === d.number }" :disabled="busy" @click="setBinding(d, false)">{{ liftAsked === d.number ? 'Press again to lift' : 'Lift' }}</button>
        </div>
      </li>
    </ol>

    <form v-if="editing" class="edit" @submit.prevent="save">
      <label>
        {{ editing.number ? `Decree ${editing.number}` : 'A new decree' }} (one line, in your own words)
        <input v-model="editing.words" :maxlength="DECREE_WORDS_MAX" placeholder="Never publish a page unless I say so." />
      </label>
      <label>
        Why it exists (only {{ props.companion }} reads this, when it asks)
        <textarea v-model="editing.reason" rows="2" maxlength="1000"></textarea>
      </label>
      <label>
        The day you said it
        <input v-model="editing.saidOn" placeholder="2026-08-16" :aria-invalid="!decreeDayOk(editing.saidOn)" />
      </label>
      <p v-if="!decreeDayOk(editing.saidOn)" class="problem">The day is written like 2026-08-16, or left empty.</p>
      <div class="row">
        <button class="primary" :disabled="!canSave">{{ editing.number ? 'Save' : 'Decree it' }}</button>
        <button type="button" :disabled="busy" @click="editing = null">Cancel</button>
      </div>
    </form>
    <div v-else class="row">
      <button type="button" :disabled="busy || full" @click="startNew">Write a decree</button>
      <span v-if="full" class="note">{{ DECREES_MAX }} decrees bind already. Lift one to write another.</span>
    </div>

    <details v-if="lists.lifted.length" class="lifted">
      <summary>Lifted ({{ lists.lifted.length }})</summary>
      <ul>
        <li v-for="d in lists.lifted" :key="d.number">
          <span class="no">{{ d.number }}</span>
          <span class="words">{{ d.words }}</span>
          <button type="button" :disabled="busy || full" @click="setBinding(d, true)">Bind again</button>
        </li>
      </ul>
    </details>
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
  </section>
</template>

<style scoped>
.decrees {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 10px 12px;
  border: 1px solid color-mix(in srgb, var(--accent) 55%, var(--line));
  border-radius: 10px;
}
.title {
  margin: 0;
  font-size: 12px;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--accent);
}
.has-tip {
  position: relative;
  display: flex;
  align-items: center;
  gap: 4px;
}
.empty,
.note {
  margin: 0;
  font-size: 12px;
  color: var(--text-dim);
}
.list,
.lifted ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.list li,
.lifted li {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  font-size: 13px;
}
.no {
  flex: none;
  min-width: 22px;
  padding: 1px 6px;
  border: 1px solid var(--line);
  border-radius: 999px;
  text-align: center;
  font-size: 11px;
  color: var(--text-dim);
}
.text {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}
.words {
  flex: 1;
  color: var(--text);
  overflow-wrap: anywhere;
}
.reason {
  font-size: 12px;
  color: var(--text-dim);
  overflow-wrap: anywhere;
}
.acts {
  display: flex;
  flex: none;
  gap: 6px;
}
.lifted summary {
  cursor: pointer;
  font-size: 12px;
  color: var(--text-dim);
}
.lifted ul {
  margin-top: 6px;
}
.lifted .words {
  color: var(--text-dim);
  text-decoration: line-through;
}
.edit {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.edit label {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 12px;
  color: var(--text-dim);
}
textarea,
input {
  box-sizing: border-box;
  width: 100%;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.25);
  color: var(--text);
  font: inherit;
  font-size: 13px;
}
input[aria-invalid='true'] {
  border-color: var(--warn);
}
.row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.problem {
  margin: 0;
  font-size: 13px;
  color: var(--warn);
}
button {
  padding: 5px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font: inherit;
  font-size: 12.5px;
  cursor: pointer;
}
button.primary {
  border-color: var(--accent);
  background: var(--accent);
  color: #07142e;
}
button.danger {
  border-color: var(--bad);
  color: var(--bad);
}
button:disabled {
  opacity: 0.45;
  cursor: default;
}
button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
</style>
