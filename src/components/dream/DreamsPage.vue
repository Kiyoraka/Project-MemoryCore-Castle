<script setup>
// The Dreams page: the changes the companion proposes to its own memory on the left, the open one on the
// right with what it WAS, what it BECOMES, WHY and the PROOF. Accept writes it, No leaves the memory as
// it is, and Undo takes an accepted one back. Nothing here is ever answered for the member.
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import HelpTip from '../HelpTip.vue'
import ModalSheet from '../ModalSheet.vue'
import SettingSwitch from '../settings/SettingSwitch.vue'
import { answerLine, kindWord, pressesOf, proofWords, shownChange, sidesOf, splitChanges, waitingWords } from './dreams.js'
import { useDreams } from './useDreams.js'

const props = defineProps({ companion: { type: String, default: 'your companion' } })
const emit = defineEmits(['close'])
const { waiting, changes, dreaming, pressing, said, problem, night, readChanges, dream, answer, setNight } = useDreams()

const LABELS = { accept: 'Accept', dismiss: 'No', undo: 'Undo' }
const NIGHT_TIP = 'Once a night, between 3 and 6 in the morning, while Castle is open, has been left alone for ten minutes and nothing runs. A dream uses your plan. It waits while five changes or more are unanswered. Nothing changes until you accept it.'

const openId = ref(0)
const showDecided = ref(false)
const heading = ref(null)
const start = ref(null)
const parts = computed(() => splitChanges(changes.value))
const listed = computed(() => (showDecided.value ? [...parts.value.waiting, ...parts.value.decided] : parts.value.waiting))
const open = computed(() => shownChange(changes.value, openId.value))
const sides = computed(() => sidesOf(open.value))

function dreamAgain() {
  // what it proposes opens by itself, not the change answered last
  openId.value = 0
  return dream()
}

async function press(change, verb) {
  // the answered change stays open, so its Undo is right there
  openId.value = change.id
  await answer(change, verb)
  // the pressed button is gone: the focus stays with the change, never on the button that took its place
  await nextTick()
  heading.value?.focus()
}

// a dream of the night, or one the companion proposes from its terminal, shows while the page is open
let timer
onMounted(() => {
  // else the sheet would focus its first button, the (?), and open its words over the page
  start.value?.focus()
  timer = setInterval(() => !pressing.value && readChanges(), 30 * 1000)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <ModalSheet tag="DREAMS" :title="`What ${props.companion} would tidy`" wide @close="emit('close')">
    <template #head>
      <span v-if="waiting !== null" class="chip" role="status">{{ waitingWords(waiting) }}</span>
      <span class="night">Dream at night<HelpTip :text="NIGHT_TIP" /><SettingSwitch :model-value="night" label="Dream at night" @update:model-value="setNight" /></span>
    </template>
    <div class="dreams">
      <aside class="side">
        <div class="now">
          <button ref="start" type="button" :disabled="dreaming" @click="dreamAgain">{{ dreaming ? 'Dreaming…' : 'Dream now' }}</button>
          <span class="dim">{{ dreaming ? 'This can take a few minutes.' : 'Uses your plan.' }}</span>
        </div>
        <p v-if="said" class="dim" role="status">{{ said }}</p>
        <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
        <div class="list">
          <button v-for="c in listed" :key="c.id" type="button" class="item" :class="{ on: open?.id === c.id, done: c.state !== 'proposed' }" :aria-current="open?.id === c.id" @click="openId = c.id">
            <span class="top"><strong>{{ c.target }}</strong><span class="pill" :class="kindWord(c.kind)">{{ kindWord(c.kind) }}</span></span>
            <span class="why">{{ c.reason }}</span>
          </button>
          <p v-if="changes === null && !problem" class="dim">Reading the changes…</p>
          <p v-else-if="changes && !parts.waiting.length" class="dim">Nothing waits for you. A dream reads the recent diary and the session memory and proposes what to tidy.</p>
        </div>
        <button v-if="parts.decided.length" type="button" class="decided" :aria-expanded="showDecided" @click="showDecided = !showDecided">{{ showDecided ? 'Hide the answered ones' : `Answered (${parts.decided.length})` }}</button>
      </aside>

      <article v-if="open" class="reader">
        <header>
          <h3 ref="heading" tabindex="-1">{{ open.target }}</h3>
          <span class="pill" :class="kindWord(open.kind)">{{ kindWord(open.kind) }}</span>
          <span v-if="open.proposedAt" class="dim when">{{ open.proposedAt }}</span>
        </header>
        <div class="sides">
          <section class="box">
            <h4>WAS</h4>
            <p v-if="!open.was" class="dim">Nothing yet. This line is new.</p>
            <div v-else class="words"><div v-for="(l, i) in sides.was" :key="i" :class="{ leaves: l.moves }">{{ l.text }}</div></div>
          </section>
          <section class="box">
            <h4>BECOMES</h4>
            <p v-if="!open.becomes" class="dim">Nothing. These words leave the memory.</p>
            <div v-else class="words"><div v-for="(l, i) in sides.becomes" :key="i" :class="{ comes: l.moves }">{{ l.text }}</div></div>
          </section>
          <section class="box">
            <h4>WHY</h4>
            <p>{{ open.reason }}</p>
          </section>
          <section class="box proof">
            <h4>PROOF</h4>
            <p>{{ proofWords(open.proof) }}</p>
          </section>
        </div>
        <p v-if="answerLine(open)" class="dim">{{ answerLine(open) }}</p>
        <div v-if="pressesOf(open).length" class="presses">
          <button v-for="verb in pressesOf(open)" :key="verb" type="button" :class="{ primary: verb === 'accept' }" :disabled="!!pressing" @click="press(open, verb)">{{ LABELS[verb] }}</button>
        </div>
      </article>
      <article v-else class="reader empty"><p class="dim">{{ listed.length ? 'Pick a change to read it here.' : 'A change shows here with its old words, its new ones, why, and the proof.' }}</p></article>
    </div>
  </ModalSheet>
</template>

<style scoped>
.chip {
  flex: none;
  padding: 3px 12px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: color-mix(in srgb, var(--accent) 20%, transparent);
  font-size: 12px;
}
.night {
  display: inline-flex;
  flex: none;
  align-items: center;
  gap: 8px;
  font-size: 13px;
}
.dreams {
  display: grid;
  grid-template-columns: minmax(240px, 32%) minmax(0, 1fr);
  gap: 16px;
  box-sizing: border-box;
  height: 100%;
  padding: 16px 20px 20px;
}
.side {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-height: 0;
}
.now {
  display: flex;
  align-items: center;
  gap: 10px;
}
.list {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 8px;
  min-height: 0;
  overflow-y: auto;
  /* room for the focus ring, which the scroller would cut */
  padding: 3px;
}
button:not(.setting-switch) {
  padding: 8px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: none;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
button:not(.setting-switch):hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--accent) 45%, var(--line));
}
button:focus-visible,
h3:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
button:disabled {
  opacity: 0.45;
  cursor: default;
}
button.primary {
  background: color-mix(in srgb, var(--accent) 25%, transparent);
}
button.item {
  display: flex;
  flex: none;
  flex-direction: column;
  gap: 4px;
  padding: 10px 12px;
  text-align: left;
}
button.item.on {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 14%, transparent);
}
button.item.done {
  opacity: 0.65;
}
.top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  min-width: 0;
}
.top strong {
  overflow: hidden;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.why {
  overflow: hidden;
  color: var(--text-dim);
  font-size: 12.5px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.pill {
  --tone: var(--accent);
  flex: none;
  padding: 1px 9px;
  border: 1px solid color-mix(in srgb, var(--tone) 55%, transparent);
  border-radius: 999px;
  background: color-mix(in srgb, var(--tone) 18%, transparent);
  font-size: 11px;
}
.pill.merge {
  --tone: var(--text-dim);
}
.pill.drop {
  --tone: var(--warn);
}
.pill.add {
  --tone: var(--good);
}
button.decided {
  text-align: left;
}
.reader {
  display: flex;
  flex-direction: column;
  gap: 14px;
  min-height: 0;
  overflow-y: auto;
  padding: 16px 20px;
  border: 1px solid var(--line);
  border-radius: 14px;
}
.reader.empty {
  align-items: center;
  justify-content: center;
}
.reader header {
  display: flex;
  align-items: center;
  gap: 12px;
}
h3 {
  margin: 0;
  font-size: 17px;
  font-weight: 600;
  overflow-wrap: anywhere;
}
.when {
  margin-left: auto;
  font-size: 12px;
  white-space: nowrap;
}
.sides {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}
.box {
  padding: 12px 14px;
  border: 1px solid var(--line);
  border-radius: 12px;
}
h4 {
  margin: 0 0 6px;
  color: var(--accent);
  font-size: 11px;
  font-weight: 500;
  letter-spacing: 0.16em;
}
p {
  margin: 0;
}
.words {
  max-height: 42vh;
  overflow-y: auto;
  overflow-wrap: anywhere;
  white-space: pre-wrap;
}
/* an empty line keeps its height */
.words > div {
  min-height: 1.55em;
}
.leaves {
  color: var(--text-dim);
  text-decoration: line-through;
}
.comes {
  background: color-mix(in srgb, var(--good) 16%, transparent);
}
.proof p {
  padding-left: 12px;
  border-left: 2px solid var(--accent);
}
.dim {
  color: var(--text-dim);
}
.now .dim,
.side > .dim {
  font-size: 12.5px;
}
.problem {
  color: var(--bad);
}
.presses {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}
.presses button {
  min-width: 110px;
}
/* a narrow window: the list on top, the change under it, and the page scrolls as one */
@media (max-width: 900px) {
  .dreams {
    grid-template-columns: minmax(0, 1fr);
    align-content: start;
    overflow-y: auto;
  }
  .list,
  .reader {
    overflow-y: visible;
  }
  .sides {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
