<script setup>
// One brain's house, day by day: its dream diary, its notes, what was said and what it did. Only shown; the one
// thing that can be asked here is its diary of the day.
import { computed, ref, watch } from 'vue'
import MarkdownText from '../MarkdownText.vue'
import { brainDiaryWrite, brainHouseDay } from '../../api/castle.js'
import { isTrouble, logWords } from './brain.js'

const props = defineProps({ house: { type: Object, required: true }, companion: { type: String, default: '' } })
const emit = defineEmits(['close', 'changed'])

const pad = (n) => String(n).padStart(2, '0')
const iso = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`
const today = iso(new Date())
const day = ref(today)
const kept = ref(null)
const problem = ref('')
const writing = ref(false)
const isToday = computed(() => day.value >= today)

let asked = 0
async function read() {
  const mine = ++asked
  problem.value = ''
  try {
    const answer = await brainHouseDay(props.house.brain.id, day.value)
    if (mine === asked) kept.value = answer
  } catch (reason) {
    if (mine === asked) problem.value = String(reason)
  }
}
watch([day, () => props.house.brain.id], read, { immediate: true })

function step(days) {
  const d = new Date(`${day.value}T12:00:00`)
  d.setDate(d.getDate() + days)
  day.value = iso(d)
}
async function write() {
  writing.value = true
  problem.value = ''
  try {
    await brainDiaryWrite(props.house.brain.id, day.value)
    await read()
    emit('changed')
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    writing.value = false
  }
}
const clock = (at) => new Date(at).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })
const worldOf = (visit) => visit.split('/')[0].replaceAll('-', ' ')
const STATE = { waiting: 'waits for you in DEV', merged: 'merged', dropped: 'dropped', unsaved: 'not saved yet: see DEV', nothing: 'changed nothing' }
const nothing = computed(() => kept.value && !kept.value.diary && !kept.value.talk.length && !kept.value.log.length && !kept.value.notes.length && !kept.value.work.length && !kept.value.story.length)
</script>

<template>
  <section class="house" :aria-label="`${house.brain.label}'s house`">
    <header>
      <h3>{{ house.brain.label }}'s house</h3>
      <button @click="emit('close')">Close</button>
    </header>
    <nav>
      <button aria-label="The day before" @click="step(-1)">‹</button>
      <span>{{ isToday ? 'Today' : day }}</span>
      <button aria-label="The day after" :disabled="isToday" @click="step(1)">›</button>
      <span class="spacer"></span>
      <button v-for="d in house.diaryDays.slice(0, 4)" :key="d" class="day" :class="{ on: d === day }" @click="day = d">{{ d.slice(5) }}</button>
    </nav>
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
    <template v-if="kept">
      <article v-if="kept.diary" class="dream">
        <h4>Its dream diary</h4>
        <MarkdownText :text="kept.diary.entry" size="chat" />
      </article>
      <button v-if="kept.talk.length || kept.work.length || kept.story.length" :disabled="writing" @click="write">{{ writing ? 'Writing…' : kept.diary ? 'Write its diary again' : 'Write its diary' }}</button>
      <template v-if="kept.notes.length">
        <h4>Its notes</h4>
        <p v-for="n in kept.notes" :key="n.atMs" class="note">{{ n.summary }}</p>
      </template>
      <template v-if="kept.talk.length">
        <h4>What was said</h4>
        <div v-for="l in kept.talk.filter((x) => x.who !== 'mark')" :key="l.atMs + l.who" class="line"><b>{{ l.who === 'member' ? 'You' : house.brain.label }}</b><MarkdownText :text="l.text" size="chat" /></div>
      </template>
      <template v-if="kept.work.length">
        <h4>What it worked on</h4>
        <p v-for="w in kept.work" :key="w.branch" class="note"><b>{{ w.task }}</b> <span class="dim">{{ STATE[w.state] ?? w.state }}</span><br />{{ w.account }}</p>
      </template>
      <template v-if="kept.story.length">
        <h4>The story it told</h4>
        <details v-for="b in kept.story" :key="`${b.visit}-${b.card.beat}`" class="note">
          <summary>{{ worldOf(b.visit) }} · beat {{ b.card.beat }}<template v-if="b.card.said"> · {{ b.card.said }}</template></summary>
          <p v-for="(l, i) in b.card.lines" :key="i"><b v-if="l.speaker">{{ l.speaker }}: </b>{{ l.text }}</p>
        </details>
      </template>
      <template v-if="kept.log.length">
        <h4>Its day</h4>
        <p v-for="(row, i) in kept.log" :key="i" class="row" :class="{ trouble: isTrouble(row) }"><time>{{ clock(row.at) }}</time> {{ logWords(row) }}</p>
      </template>
      <p v-if="nothing" class="dim">Nothing was said that day.</p>
    </template>
  </section>
</template>

<style scoped>
.house { display: flex; flex-direction: column; gap: 8px; padding: 12px; border: 1px solid var(--line); border-radius: 12px; }
header, nav { display: flex; align-items: center; gap: 8px; }
header { justify-content: space-between; }
h3, h4, p { margin: 0; }
h3 { font-size: 14px; }
h4 { margin-top: 6px; color: var(--text-dim); font-size: 11px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; }
.spacer { flex: 1; }
.dream { padding: 10px 12px; border-left: 2px solid var(--accent); background: color-mix(in srgb, var(--accent) 7%, transparent); border-radius: 0 8px 8px 0; }
.line, .note, .row { font-size: 13px; line-height: 1.5; overflow-wrap: anywhere; }
.line b { color: var(--text-dim); font-size: 12px; font-weight: 500; }
.row, .dim, time { color: var(--text-dim); font-size: 12px; }
.trouble, .problem { color: var(--warn); font-size: 12.5px; }
button { align-self: flex-start; padding: 4px 10px; border: 1px solid var(--line); border-radius: 8px; background: transparent; color: var(--text); font-size: 12px; cursor: pointer; }
button.on, button:hover:not(:disabled), button:focus-visible { border-color: var(--accent); outline: none; }
button:disabled { opacity: 0.5; cursor: default; }
</style>
