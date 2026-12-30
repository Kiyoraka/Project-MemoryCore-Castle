<script setup>
// Every report from this computer: its state, what we answered, and what was sent, word for word. Above
// them, whether Castle may send by itself.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { openUrl, reportTakeBack } from '../../api/castle.js'
import MarkdownText from '../MarkdownText.vue'
import ModalSheet from '../ModalSheet.vue'
import SettingChoice from '../settings/SettingChoice.vue'
import GitHubDoor from './GitHubDoor.vue'
import { MODES, stateOf, voicesLine } from './reports.js'
import { choose, looked, openWriter, refresh, store, take } from './store.js'
import './reports.css'

const emit = defineEmits(['close'])
const one = computed(() => store.reports.find((r) => r.id === store.chosen) ?? store.reports[0] ?? null)
const asking = ref(false)
const busy = ref(false)
const problem = ref('')
watch(one, () => {
  asking.value = false
  problem.value = ''
})
const when = (at) => new Date(at * 1000).toLocaleString(undefined, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })
const day = (iso) => (iso ? new Date(iso).toLocaleDateString(undefined, { day: 'numeric', month: 'short' }) : '')

async function takeBack() {
  busy.value = true
  problem.value = ''
  try {
    take(await reportTakeBack(one.value.id))
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = false
    asking.value = false
  }
}
onMounted(() => refresh())
onBeforeUnmount(looked)
</script>

<template>
  <ModalSheet wide tag="REPORTS" title="Problem reports" @close="emit('close')">
    <div class="rp page">
      <div class="bar">
        <span>When Castle meets a problem</span>
        <SettingChoice :model-value="store.mode" :options="MODES" label="When Castle meets a problem" @update:model-value="(m) => choose(m).catch(() => {})" />
        <span class="cells" aria-hidden="true"><i v-for="n in store.aDay" :key="n" :class="{ full: n <= store.today }"></i></span>
        <span class="quiet">{{ store.today }} of {{ store.aDay }} by itself today</span>
        <span class="space"></span>
        <button type="button" :disabled="store.busy" @click="refresh">{{ store.busy ? 'Looking…' : 'Look again' }}</button>
        <button type="button" class="primary" @click="openWriter">Report a problem</button>
      </div>
      <p v-if="store.problem" class="quiet note" role="status">{{ store.problem }}</p>
      <div class="columns">
        <section class="list" aria-label="Sent from this computer">
          <h3>SENT FROM THIS COMPUTER</h3>
          <button v-for="r in store.reports" :key="r.id" type="button" class="one" :class="{ on: r.id === one?.id }" :aria-pressed="r.id === one?.id" @click="store.chosen = r.id">
            <i class="dot" :class="stateOf(r).tone" aria-hidden="true"></i>
            <span class="name">{{ r.title }}<small>{{ stateOf(r).word }} · {{ when(r.at) }}</small></span>
            <span v-if="r.fresh" class="new">new</span>
            <span v-if="r.number" class="nr">#{{ r.number }}</span>
          </button>
          <p v-if="!store.reports.length" class="quiet">Nothing yet. What you report stands here, with what became of it.</p>
        </section>
        <section v-if="one" class="detail" :aria-label="one.title">
          <article class="box">
            <header><span class="state" :class="stateOf(one).tone">{{ stateOf(one).word }}</span> <strong>{{ one.title }}</strong> <span v-if="one.auto" class="state">by itself</span></header>
            <p v-if="voicesLine(one)">{{ voicesLine(one) }}</p>
            <p v-if="one.plusOne" class="quiet">It was known already. Yours is counted with it.</p>
            <template v-if="!one.number">
              <p class="quiet">{{ one.problem || 'It goes as soon as it can.' }}</p>
              <GitHubDoor />
            </template>
            <div v-for="a in one.answers" :key="a.at" class="answer">
              <small class="quiet">{{ a.from }} · {{ day(a.at) }}</small>
              <MarkdownText :text="a.text" size="reader" />
            </div>
            <button v-if="one.url" type="button" class="link" @click="openUrl(one.url)">See it on GitHub, or answer there</button>
          </article>
          <article class="box">
            <h3>WHAT THIS COMPUTER SENT, WORD FOR WORD</h3>
            <pre>{{ one.title }}

{{ one.body }}</pre>
            <p v-if="one.picture" class="quiet">With one picture.</p>
          </article>
          <footer>
            <span v-if="problem" class="bad" role="alert">{{ problem }}</span>
            <template v-if="asking">
              <span>{{ one.number && !one.plusOne ? 'Its words go and it is closed. GitHub keeps the old words in its history.' : one.number ? 'Your +1 goes away.' : 'It is thrown away here.' }}</span>
              <button type="button" :disabled="busy" @click="takeBack">{{ busy ? 'Taking it back…' : 'Take it back' }}</button>
              <button type="button" @click="asking = false">Keep it</button>
            </template>
            <button v-else type="button" @click="asking = true">Take my report back</button>
          </footer>
        </section>
        <section v-else class="detail"><GitHubDoor /></section>
      </div>
    </div>
  </ModalSheet>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  height: 100%;
}
.bar {
  display: flex;
  flex: none;
  flex-wrap: wrap;
  align-items: center;
  gap: 14px;
  padding: 14px 24px;
  border-bottom: 1px solid var(--line);
}
.space {
  flex: 1;
}
.cells {
  display: flex;
  gap: 4px;
}
.cells i {
  width: 22px;
  height: 8px;
  border: 1px solid var(--line);
  border-radius: 4px;
}
.cells .full {
  background: var(--accent);
}
.note {
  margin: 0;
  padding: 10px 24px 0;
}
.columns {
  display: grid;
  grid-template-columns: minmax(280px, 5fr) 7fr;
  flex: 1;
  gap: 18px;
  min-height: 0;
  padding: 18px 24px;
}
.list,
.detail {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-height: 0;
  overflow-y: auto;
}
.rp .one {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
  text-align: left;
}
.rp .one.on {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 18%, transparent);
}
.name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.name small {
  display: block;
  color: var(--text-dim);
}
.dot {
  flex: none;
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: var(--text-dim);
}
.dot.good {
  background: var(--good);
}
.dot.seen {
  background: var(--accent);
}
.dot.wait {
  background: var(--warn);
}
.nr,
.new,
.state {
  flex: none;
  padding: 1px 9px;
  border: 1px solid var(--line);
  border-radius: 999px;
  color: var(--text-dim);
  font-size: 12px;
}
.new,
.state.seen {
  border-color: var(--accent);
  color: var(--text);
}
.state.good {
  border-color: var(--good);
  color: var(--good);
}
.state.wait {
  border-color: var(--warn);
  color: var(--warn);
}
.box {
  padding: 16px 18px;
  border: 1px solid var(--line);
  border-radius: 12px;
}
.box p {
  margin: 10px 0 0;
}
.box header strong {
  margin: 0 6px;
  font-size: 15px;
}
.answer {
  margin: 12px 0;
  padding: 10px 14px;
  border-left: 3px solid var(--accent);
}
.box .link {
  margin-top: 12px;
}
pre {
  margin: 10px 0 0;
  font-family: ui-monospace, Consolas, monospace;
  font-size: 12.5px;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
footer {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
}
</style>
