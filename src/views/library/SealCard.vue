<script setup>
// A ruler's seal, in My tech (ruler_seal.rs; his word, Dec 4 2026: rulers make their seal here and
// he approves it). Make my seal keeps the private half on this computer and asks for Kiyo's
// approval; with an approved seal a room pack's folder is sealed into a .castlepack ready to offer.
import { computed, onMounted, ref } from 'vue'
import { chooseFolder, sealMake, sealPackFolder, sealState } from '../../api/castle.js'
import HelpTip from '../../components/HelpTip.vue'

const seal = ref(null)
const working = ref('')
const note = ref('')
const sealedAt = ref('')

async function read() {
  try { seal.value = await sealState() } catch (e) { seal.value = { state: 'unknown', problem: String(e?.message ?? e) } }
}
onMounted(read)

const STATE_WORDS = {
  none: 'You have no seal yet.',
  waiting: "Waiting for Kiyo's approval.",
  approved: 'Approved by Kiyo.',
  taken_back: 'Kiyo took this seal back. Packs sealed with it wait; make a new seal and ask again.',
  unknown: 'The seal could not be read just now.',
}
const words = computed(() => STATE_WORDS[seal.value?.state] ?? STATE_WORDS.unknown)
const approved = computed(() => seal.value?.state === 'approved' && seal.value?.matches)
// a seal kept on another computer: its private half is not here to seal with
const elsewhere = computed(() => seal.value?.state === 'approved' && !seal.value?.here)
const canMake = computed(() => ['none', 'taken_back'].includes(seal.value?.state) || (seal.value?.state === 'waiting' && !seal.value?.here))

async function make() {
  working.value = 'make'
  note.value = ''
  try { seal.value = await sealMake() } catch (e) { note.value = String(e?.message ?? e) } finally { working.value = '' }
}

async function sealFolder() {
  const folder = await chooseFolder("Choose your room pack's folder (with its pack.json)")
  if (!folder) return
  working.value = 'seal'
  note.value = ''
  sealedAt.value = ''
  try {
    sealedAt.value = await sealPackFolder(folder)
    note.value = 'Sealed. Offering a room pack opens when the Portfolio takes them; your sealed pack is ready.'
  } catch (e) {
    note.value = String(e?.message ?? e)
  } finally {
    working.value = ''
  }
}
</script>

<template>
  <div class="seal-card" aria-label="Your seal">
    <div class="row">
      <span class="tt-size">Your seal</span>
      <span class="state" :class="seal?.state">{{ seal ? words : 'Reading…' }}</span>
      <span v-if="seal?.keyId" class="key" :title="'Your seal\'s id'">{{ seal.keyId }}</span>
      <button v-if="canMake" class="research small" :disabled="!!working" @click="make">{{ working === 'make' ? 'Making…' : 'Make my seal' }}</button>
    </div>
    <p v-if="seal?.problem" class="tt-empty">{{ seal.problem }}</p>
    <p v-if="elsewhere" class="tt-empty">This seal was made on another computer; seal your packs there.</p>
    <div class="row">
      <span class="tt-size">Room pack</span>
      <button class="research small" :disabled="!approved || !!working" :title="approved ? '' : 'Your seal must be approved first'" @click="sealFolder">{{ working === 'seal' ? 'Sealing…' : 'Choose its folder and seal' }}</button>
    </div>
    <p v-if="note" class="tt-empty">{{ note }}</p>
    <p v-if="sealedAt" class="path">{{ sealedAt }}</p>
    <p class="hint has-tip">How seals work<HelpTip block text="Every room pack carries a seal: Kiyo's, or a ruler's he approved. Your seal's private half never leaves this computer. A pack with no seal opens only for its maker, from its own folder." /></p>
  </div>
</template>

<style scoped>
.seal-card {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 10px;
}
.row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.state { font-size: 13px; color: var(--text); }
.state.approved { color: var(--good); }
.state.waiting { color: var(--accent); }
.state.taken_back { color: var(--warn); }
.key {
  font: 11px ui-monospace, Consolas, monospace;
  color: var(--text-dim);
  border: 1px solid var(--line);
  border-radius: 999px;
  padding: 0 7px;
}
.path {
  margin: 0;
  font: 11px ui-monospace, Consolas, monospace;
  color: var(--text-dim);
  word-break: break-all;
}
.hint {
  margin: 0;
  font-size: 11px;
  color: var(--text-dim);
}
</style>
