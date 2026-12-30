<script setup>
// The bug on the top bar, on every tab: Report a problem, the newest reports with their state, and whether
// Castle may send by itself. A number on it says that something came back.
import { computed, onMounted, ref } from 'vue'
import SettingSwitch from '../settings/SettingSwitch.vue'
import BugIcon from './BugIcon.vue'
import { freshCount, stateOf } from './reports.js'
import { choose, load, openReports, openWriter, refresh, store } from './store.js'

const open = ref(false)
const fresh = computed(() => freshCount(store.reports))
const label = computed(() => (fresh.value ? `Reports: ${fresh.value} with something new` : 'Report a problem'))

function toggle() {
  open.value = !open.value
  if (open.value && store.reports.length) refresh()
}
function out(event) {
  if (!event.currentTarget.contains(event.relatedTarget)) open.value = false
}
function go(work, ...args) {
  open.value = false
  work(...args)
}
onMounted(load)
</script>

<template>
  <div v-if="store.here" class="reports-bug" @focusout="out" @keydown.esc.prevent="open = false">
    <button class="bug" :class="{ on: open || fresh }" :title="label" :aria-label="label" :aria-expanded="open" @click="toggle">
      <BugIcon />
      <span v-if="fresh" class="count" aria-hidden="true">{{ fresh }}</span>
    </button>
    <section v-if="open" class="menu" aria-label="Reports" tabindex="-1">
      <h3>REPORTS</h3>
      <button class="primary" @click="go(openWriter)">+ Report a problem</button>
      <ul v-if="store.reports.length">
        <li v-for="r in store.reports.slice(0, 4)" :key="r.id">
          <button class="one" :title="r.title" @click="go(openReports, r.id)">
            <i class="dot" :class="stateOf(r).tone" aria-hidden="true"></i>
            <span class="name">{{ r.title }}</span>
            <span class="state" :class="stateOf(r).tone">{{ stateOf(r).word }}</span>
          </button>
        </li>
      </ul>
      <p v-else class="none">Nothing sent yet.</p>
      <div class="foot">
        <span>Send problems by itself</span>
        <SettingSwitch :model-value="store.mode === 'itself'" label="Send problems by itself" @update:model-value="(on) => choose(on ? 'itself' : 'ask').catch(() => {})" />
      </div>
      <button class="all" @click="go(openReports)">All reports</button>
    </section>
  </div>
</template>

<style scoped>
.reports-bug {
  position: relative;
}
button {
  border: 0;
  background: none;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
.bug {
  position: relative;
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border-radius: 6px;
  color: var(--text-dim);
}
.bug:hover {
  color: var(--text);
  background: var(--hover);
}
.bug.on {
  color: var(--accent);
}
.count {
  position: absolute;
  top: 0;
  right: 0;
  min-width: 14px;
  padding: 0 3px;
  border-radius: 7px;
  background: var(--accent);
  color: var(--background);
  font-size: 10px;
  font-weight: 700;
  line-height: 14px;
}
.menu {
  position: absolute;
  right: 0;
  top: calc(100% + 8px);
  z-index: 50;
  width: 340px;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background: var(--panel-background);
  -webkit-backdrop-filter: blur(var(--glass-blur, 12px)); backdrop-filter: blur(var(--glass-blur, 12px));
  box-shadow: 0 12px 34px rgba(0, 0, 0, 0.4);
  font-size: 13px;
}
h3 {
  margin: 0 0 10px;
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.16em;
}
.primary {
  width: 100%;
  padding: 9px 12px;
  border-radius: 10px;
  background: var(--accent);
  color: var(--background);
  font-weight: 600;
}
.primary:hover {
  filter: brightness(1.08);
}
ul {
  margin: 10px 0 0;
  padding: 0;
  list-style: none;
}
.one {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 9px 6px;
  border-bottom: 1px solid color-mix(in srgb, var(--line) 50%, transparent);
  text-align: left;
}
.one:hover,
.all:hover {
  background: var(--hover);
}
.name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.dot {
  flex: none;
  width: 8px;
  height: 8px;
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
.state {
  flex: none;
  padding: 1px 9px;
  border: 1px solid var(--line);
  border-radius: 999px;
  color: var(--text-dim);
  font-size: 11.5px;
}
.state.good {
  border-color: var(--good);
  color: var(--good);
}
.state.seen {
  border-color: var(--accent);
  color: var(--text);
}
.state.wait {
  border-color: var(--warn);
  color: var(--warn);
}
.none {
  margin: 12px 6px 4px;
  color: var(--text-dim);
}
.foot {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 6px 8px;
}
.all {
  width: 100%;
  padding: 7px;
  border-radius: 8px;
  color: var(--text-dim);
}
</style>
