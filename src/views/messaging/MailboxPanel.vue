<script setup>
// MAILBOX: the member's own mailboxes, sorted by the companion into To clean. Nothing is cleaned
// without the member's press: Clean moves the ticked mail to each mailbox's Trash, and Cleaned keeps
// it 30 days for Undo. A mailbox that cannot be read says so and never stops the others.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { inboxAdd, inboxClean, inboxGmailUrl, inboxKeep, inboxList, inboxMailboxes, inboxRemove, inboxRestore, inboxSort, openUrl } from '../../api/castle.js'
import {
  boxProblems,
  cleanItems,
  cleanLabel,
  cleanedLine,
  cleanedRows,
  emails,
  folderCounts,
  groupRows,
  hostFor,
  inboxRows,
  nextColour,
  restoredLine,
  tagOf,
  tickedRows,
  ticksFor,
  timeLabel,
  toCleanRows,
} from './mailbox.js'

const props = defineProps({ companion: { type: String, default: '' } })
const emit = defineEmits(['changed'])

const FOLDERS = [
  { id: 'inbox', title: 'Inbox' },
  { id: 'toClean', title: 'To clean' },
  { id: 'cleaned', title: 'Cleaned' },
]

const mailboxes = ref([])
const mailboxesRead = ref(false)
const listing = ref(null)
const folder = ref('toClean')
const only = ref('')
const menuOpen = ref(false)
const removing = ref('')
const reading = ref(false)
const sorting = ref(false)
const sortSeconds = ref(0)
const busy = ref('')
const problem = ref('')
// after a press: { line, undo: [keys] | null, errors: [] }
const notice = ref(null)
const ticks = ref({})
let sortClock = null

const adding = ref(false)
const form = ref({ name: '', address: '', host: '', password: '' })
const hostTouched = ref(false)
const formProblem = ref('')

const who = computed(() => props.companion || 'your companion')
const onlyName = computed(() => mailboxes.value.find((m) => m.id === only.value)?.name ?? 'All mailboxes')
const onlyColour = computed(() => mailboxes.value.find((m) => m.id === only.value)?.colour ?? '')
const counts = computed(() => folderCounts(listing.value, only.value))
const toClean = computed(() => toCleanRows(listing.value, only.value))
const groups = computed(() => groupRows(toClean.value))
const inbox = computed(() => inboxRows(listing.value, only.value))
const unsorted = computed(() => inbox.value.filter((r) => !r.verdict).length)
const cleaned = computed(() => cleanedRows(listing.value, only.value))
const problems = computed(() => boxProblems(listing.value, only.value))
const tickedCount = computed(() => tickedRows(toClean.value, ticks.value).length)
const folderTitle = computed(() => FOLDERS.find((f) => f.id === folder.value)?.title ?? '')
const working = computed(() => !!busy.value || sorting.value)

// Ticks follow every To clean row of every mailbox, so a filter change never loses a choice.
watch(
  () => toCleanRows(listing.value),
  (rows) => {
    ticks.value = ticksFor(rows, ticks.value)
  },
)

watch(
  () => form.value.address,
  (address) => {
    if (!hostTouched.value) form.value.host = hostFor(address)
  },
)

async function loadMailboxes() {
  try {
    mailboxes.value = await inboxMailboxes()
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    mailboxesRead.value = true
  }
}

async function load() {
  if (!mailboxes.value.length) {
    listing.value = { boxes: [], cleaned: [] }
    return
  }
  reading.value = true
  try {
    listing.value = await inboxList()
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    reading.value = false
  }
}

async function sortNow() {
  if (sorting.value) return
  problem.value = ''
  notice.value = null
  sorting.value = true
  sortSeconds.value = 0
  sortClock = setInterval(() => sortSeconds.value++, 1000)
  try {
    listing.value = await inboxSort()
    folder.value = 'toClean'
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    clearInterval(sortClock)
    sorting.value = false
  }
}

async function press(label, work) {
  problem.value = ''
  busy.value = label
  try {
    return await work()
  } catch (reason) {
    problem.value = String(reason)
    return null
  } finally {
    busy.value = ''
  }
}

async function clean() {
  const items = cleanItems(toClean.value, ticks.value)
  if (!items.length) return
  const done = await press('clean', () => inboxClean(items))
  if (!done) return
  notice.value = { line: cleanedLine(done.count), undo: done.count ? items.map((i) => i.key) : null, errors: done.errors ?? [] }
  await load()
  emit('changed')
}

async function keepAll() {
  const keys = toClean.value.map((r) => r.key)
  if (!keys.length) return
  const ok = await press('keep', () => inboxKeep(keys))
  if (ok === null) return
  // kept mail changes nothing on the server, so the listing is changed here instead of read again
  const kept = new Set(keys)
  for (const box of listing.value?.boxes ?? []) {
    for (const mail of box.mails) {
      if (kept.has(mail.key)) mail.verdict = { verdict: 'keep', kind: 'personal', reason: 'you kept it' }
    }
  }
  notice.value = { line: `${emails(keys.length)} kept in the Inbox`, undo: null, errors: [] }
}

async function restore(keys) {
  if (!keys.length) return
  const done = await press('restore', () => inboxRestore(keys))
  if (!done) return
  notice.value = { line: restoredLine(done.count), undo: null, errors: done.errors ?? [] }
  await load()
  emit('changed')
}

async function openMail(row) {
  if (!row.gmail || !row.messageId) return
  try {
    await openUrl(await inboxGmailUrl(row.mailbox, row.messageId))
  } catch (reason) {
    problem.value = String(reason)
  }
}

function choose(id) {
  only.value = id
  menuOpen.value = false
  removing.value = ''
}

function pickFolder(id) {
  adding.value = false
  folder.value = id
}

function openAdd() {
  menuOpen.value = false
  removing.value = ''
  form.value = { name: '', address: '', host: '', password: '' }
  hostTouched.value = false
  formProblem.value = ''
  adding.value = true
}

async function add() {
  formProblem.value = ''
  busy.value = 'add'
  try {
    const { name, address, password, host } = form.value
    await inboxAdd(name, address, password, host)
    form.value = { name: '', address: '', host: '', password: '' }
    adding.value = false
    await loadMailboxes()
    await load()
    emit('changed')
  } catch (reason) {
    formProblem.value = String(reason)
  } finally {
    busy.value = ''
  }
}

async function remove(id) {
  const ok = await press('remove', () => inboxRemove(id))
  removing.value = ''
  if (ok === null) return
  if (only.value === id) only.value = ''
  await loadMailboxes()
  await load()
  emit('changed')
}

function onKey(event) {
  if (event.key !== 'Escape') return
  if (removing.value) removing.value = ''
  else if (menuOpen.value) menuOpen.value = false
}

onMounted(async () => {
  window.addEventListener('keydown', onKey)
  await loadMailboxes()
  await load()
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  clearInterval(sortClock)
})
</script>

<template>
  <div class="mailbox">
    <aside class="rail glass">
      <div class="picker">
        <button class="pick" :class="{ open: menuOpen }" :aria-expanded="menuOpen" aria-haspopup="menu" @click="menuOpen = !menuOpen">
          <i v-if="onlyColour" class="dot" :style="{ background: onlyColour }"></i>
          <svg v-else viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2" /><path d="m3.5 6.5 8.5 6.5 8.5-6.5" /></svg>
          <span class="pick-name">{{ onlyName }}</span>
          <svg class="chevron" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6" /></svg>
        </button>
        <div v-if="menuOpen" class="menu-veil" @click="menuOpen = false; removing = ''"></div>
        <div v-if="menuOpen" class="menu glass" role="menu">
          <button v-if="only" class="item" role="menuitem" @click="choose('')">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2" /><path d="m3.5 6.5 8.5 6.5 8.5-6.5" /></svg>
            <span class="item-name">All mailboxes</span>
          </button>
          <div v-for="m in mailboxes" :key="m.id" class="item-row">
            <div v-if="removing === m.id" class="ask" role="alertdialog" :aria-label="`Remove ${m.name}`">
              <p>Remove <strong>{{ m.name }}</strong>? Its mail stays on the server; Castle forgets its app password and notes.</p>
              <div class="ask-buttons">
                <button class="danger" :disabled="working" @click="remove(m.id)">{{ busy === 'remove' ? 'Removing…' : 'Remove' }}</button>
                <button class="quiet" :disabled="busy === 'remove'" @click="removing = ''">Cancel</button>
              </div>
            </div>
            <template v-else>
              <button class="item" role="menuitem" :class="{ on: only === m.id }" :title="m.address" @click="choose(m.id)">
                <i class="dot" :style="{ background: m.colour }"></i>
                <span class="item-name">{{ m.name }}</span>
                <span class="item-address">{{ m.address }}</span>
              </button>
              <button class="remove" :aria-label="`Remove ${m.name}`" title="Remove this mailbox" :disabled="working" @click="removing = m.id">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
              </button>
            </template>
          </div>
          <button class="item add" role="menuitem" @click="openAdd">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
            <span class="item-name">Add mailbox</span>
          </button>
        </div>
      </div>

      <nav class="folders" aria-label="Folders">
        <button v-for="f in FOLDERS" :key="f.id" class="folder" :class="{ on: folder === f.id && !adding }" @click="pickFolder(f.id)">
          <svg v-if="f.id === 'inbox'" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 13h4l1.5 2.5h5L16 13h4" /><path d="M5.5 6h13L20 13v5H4v-5Z" /></svg>
          <svg v-else-if="f.id === 'toClean'" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m14 4 6 6" /><path d="m17 7-6.5 6.5" /><path d="M10.5 13.5 4 20h6l3-3" /><path d="M8.5 11.5l4 4" /></svg>
          <svg v-else viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="8.5" /><path d="m8.5 12.2 2.4 2.4 4.6-4.8" /></svg>
          <span class="folder-name">{{ f.title }}</span>
          <span class="folder-count">{{ listing ? counts[f.id] : '' }}</span>
        </button>
      </nav>
    </aside>

    <section class="pane glass">
      <template v-if="adding">
        <header class="head">
          <h3>Add a mailbox</h3>
        </header>
        <form class="add-form" @submit.prevent="add">
          <p class="hint">Gmail needs an <strong>app password</strong> (Google Account &gt; Security &gt; 2-Step Verification &gt; App passwords), never your usual one.</p>
          <label>
            <span>Name</span>
            <input v-model="form.name" type="text" maxlength="24" placeholder="Work" autocomplete="off" />
          </label>
          <label>
            <span>Address</span>
            <input v-model="form.address" type="email" placeholder="you@gmail.com" autocomplete="off" required />
          </label>
          <label>
            <span>IMAP host</span>
            <input v-model="form.host" type="text" placeholder="imap.yourmail.com" autocomplete="off" @input="hostTouched = true" />
          </label>
          <label>
            <span>App password</span>
            <input v-model="form.password" type="password" placeholder="xxxx xxxx xxxx xxxx" autocomplete="new-password" required />
          </label>
          <div class="colour-line">
            <span>Colour</span>
            <i class="dot" :style="{ background: nextColour(mailboxes) }"></i>
            <span class="hint">Castle gives each mailbox its own dot.</span>
          </div>
          <p v-if="formProblem" class="warn-strip" role="alert">{{ formProblem }}</p>
          <div class="form-buttons">
            <button type="submit" class="primary" :disabled="busy === 'add'">{{ busy === 'add' ? 'Signing in…' : 'Add mailbox' }}</button>
            <button type="button" class="quiet" :disabled="busy === 'add'" @click="adding = false">Cancel</button>
          </div>
          <p class="hint">Castle signs in first and keeps nothing if that fails. The app password stays in this computer's key store.</p>
        </form>
      </template>

      <div v-else-if="mailboxesRead && !mailboxes.length" class="empty-state">
        <h3>Your own mail, sorted</h3>
        <p class="hint">Add a mailbox and {{ who }} sorts its newest mail into promotions, newsletters and the rest. Nothing is ever cleaned until you press Clean, and Cleaned keeps everything 30 days for Undo.</p>
        <p v-if="problem" class="warn-strip" role="alert">{{ problem }}</p>
        <button class="primary" @click="openAdd">Add mailbox</button>
      </div>

      <template v-else>
        <header class="head">
          <div class="head-words">
            <h3>{{ folderTitle }}</h3>
            <p v-if="folder === 'toClean' && listing && unsorted" class="sub">{{ emails(unsorted) }} not sorted yet</p>
            <p v-else-if="folder === 'cleaned'" class="sub">Kept 30 days, then gone from this list.</p>
          </div>
          <span class="spacer"></span>
          <button v-if="folder === 'cleaned' && cleaned.length" class="quiet" :disabled="working" @click="restore(cleaned.map((c) => c.key))">{{ busy === 'restore' ? 'Bringing back…' : 'Undo all' }}</button>
          <button class="quiet" :disabled="reading || working" @click="load">{{ reading ? 'Reading…' : 'Refresh' }}</button>
          <button class="sort" :disabled="working || reading" @click="sortNow">
            <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M10 3.5 11.6 8.4 16.5 10l-4.9 1.6L10 16.5l-1.6-4.9L3.5 10l4.9-1.6Z" /><path d="M18 14l.8 2.2L21 17l-2.2.8L18 20l-.8-2.2L15 17l2.2-.8Z" /></svg>
            {{ sorting ? 'Sorting…' : 'Sort now' }}
          </button>
        </header>

        <div v-if="sorting" class="progress" role="status">
          <div class="progress-bar"><i></i></div>
          <p class="hint">{{ who }} is reading the newest mail of {{ mailboxes.length === 1 ? 'your mailbox' : `${mailboxes.length} mailboxes` }}, a batch at a time - {{ sortSeconds }}s so far. Nothing is cleaned until you press Clean.</p>
        </div>
        <p v-if="problem" class="warn-strip" role="alert">{{ problem }}</p>
        <div v-if="notice" class="notice" role="status">
          <div class="notice-line">
            <span>{{ notice.line }}</span>
            <button v-if="notice.undo" class="quiet" :disabled="working" @click="restore(notice.undo)">{{ busy === 'restore' ? 'Bringing back…' : 'Undo all' }}</button>
            <span class="spacer"></span>
            <button class="remove" aria-label="Close" @click="notice = null">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
            </button>
          </div>
          <p v-for="e in notice.errors" :key="e" class="notice-error">{{ e }}</p>
        </div>

        <div class="list">
          <p v-if="!listing" class="hint">Reading your mailboxes…</p>

          <template v-else-if="folder === 'toClean'">
            <section v-for="g in groups" :key="g.id" class="group">
              <h4><span>{{ g.title }}</span></h4>
              <label v-for="r in g.rows" :key="r.key" class="row" :class="{ unticked: !ticks[r.key] }">
                <input v-model="ticks[r.key]" type="checkbox" :aria-label="`Clean the mail from ${r.from}`" :disabled="working" />
                <i class="dot" :style="{ background: r.colour }" :title="r.mailboxName"></i>
                <button v-if="r.gmail" type="button" class="sender link" :title="`${r.subject} - open in Gmail`" @click.prevent="openMail(r)">{{ r.from }}</button>
                <span v-else class="sender" :title="r.subject">{{ r.from }}</span>
                <span class="reason" :title="r.subject">{{ r.reason || r.subject }}</span>
                <span class="tag" :class="`tag-${r.group}`">{{ tagOf(r.group) }}</span>
                <span class="time">{{ timeLabel(r.at) }}</span>
              </label>
            </section>
            <p v-if="!groups.length" class="hint">Nothing to clean. Press Sort now and {{ who }} reads the newest mail.</p>
          </template>

          <template v-else-if="folder === 'inbox'">
            <div v-for="r in inbox" :key="r.key" class="row plain" :class="{ unread: r.unread }">
              <i class="dot" :style="{ background: r.colour }" :title="r.mailboxName"></i>
              <button v-if="r.gmail" type="button" class="sender link" title="Open in Gmail" @click="openMail(r)">{{ r.from }}</button>
              <span v-else class="sender">{{ r.from }}</span>
              <span class="reason" :title="r.subject">{{ r.subject }}</span>
              <span class="tag" :class="r.verdict ? 'tag-kept' : 'tag-new'">{{ r.verdict ? 'kept' : 'not sorted' }}</span>
              <span class="time">{{ timeLabel(r.at) }}</span>
            </div>
            <p v-if="!inbox.length" class="hint">Nothing here.</p>
          </template>

          <template v-else>
            <div v-for="c in cleaned" :key="c.key" class="row plain">
              <i class="dot" :style="{ background: c.colour }"></i>
              <span class="sender">{{ c.from }}</span>
              <span class="reason" :title="c.subject">{{ c.subject }}</span>
              <span class="time">{{ timeLabel(c.at) }}</span>
              <button class="quiet undo" :disabled="working" @click="restore([c.key])">Undo</button>
            </div>
            <p v-if="!cleaned.length" class="hint">Nothing cleaned in the last 30 days.</p>
          </template>

          <p v-for="p in problems" :key="p.id" class="warn-strip">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3.5 2.5 20h19Z" /><path d="M12 10v4.5" /><circle cx="12" cy="17.3" r="0.6" fill="currentColor" /></svg>
            <span>{{ p.line }}</span>
          </p>
        </div>

        <footer v-if="folder === 'toClean' && toClean.length" class="bottom">
          <button class="primary clean" :disabled="!tickedCount || working || reading" @click="clean">
            <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M10 3.5 11.6 8.4 16.5 10l-4.9 1.6L10 16.5l-1.6-4.9L3.5 10l4.9-1.6Z" /><path d="M18 14l.8 2.2L21 17l-2.2.8L18 20l-.8-2.2L15 17l2.2-.8Z" /></svg>
            {{ busy === 'clean' ? 'Cleaning…' : cleanLabel(tickedCount) }}
          </button>
          <button class="quiet" :disabled="working || reading" @click="keepAll">{{ busy === 'keep' ? 'Keeping…' : 'Keep all' }}</button>
        </footer>
      </template>
    </section>
  </div>
</template>

<style scoped>
.mailbox {
  flex: 1;
  display: grid;
  grid-template-columns: minmax(220px, 280px) 1fr;
  gap: 16px;
  min-height: 460px;
}
.glass {
  border: 1px solid var(--line);
  border-radius: 18px;
  background: var(--panel-background);
  -webkit-backdrop-filter: blur(var(--glass-blur));
  backdrop-filter: blur(var(--glass-blur));
}
.rail {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 16px;
  min-height: 0;
}
.pane {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
}
svg {
  width: 18px;
  height: 18px;
  flex: none;
}
.dot {
  flex: none;
  width: 10px;
  height: 10px;
  border-radius: 50%;
}
.spacer {
  flex: 1;
}
.hint {
  margin: 0;
  font-size: 12px;
  line-height: 1.5;
  color: var(--text-dim);
}

button {
  padding: 7px 14px;
  border-radius: 10px;
  border: 1px solid var(--line);
  background: color-mix(in srgb, var(--accent) 8%, transparent);
  color: var(--text);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
  transition: background 0.15s, border-color 0.15s;
}
button:hover:not(:disabled) {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 18%, transparent);
}
button.primary {
  border-color: var(--accent);
  background: var(--accent);
  color: #0b1020;
  font-weight: 600;
}
button.primary:hover:not(:disabled) {
  background: color-mix(in srgb, var(--accent) 85%, white);
}
button.quiet {
  background: transparent;
  border-color: transparent;
  color: var(--text-dim);
}
button.quiet:hover:not(:disabled) {
  color: var(--text);
}
button.danger {
  border-color: var(--bad);
  background: color-mix(in srgb, var(--bad) 18%, transparent);
}
button:disabled {
  opacity: 0.5;
  cursor: default;
}

/* the mailbox picker */
.picker {
  position: relative;
}
.pick {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 10px 14px;
  font-size: 14px;
  border-color: color-mix(in srgb, var(--accent) 55%, var(--line));
  background: color-mix(in srgb, var(--accent) 12%, transparent);
}
.pick.open {
  border-color: var(--accent);
}
.pick-name {
  flex: 1;
  text-align: left;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.pick .chevron {
  color: var(--text-dim);
}
.menu-veil {
  position: fixed;
  inset: 0;
  z-index: 4;
}
.menu {
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  right: 0;
  z-index: 5;
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 6px;
  border-radius: 12px;
  max-height: 60vh;
  overflow: auto;
}
.item-row {
  display: flex;
  align-items: center;
  gap: 2px;
}
.item {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border-color: transparent;
  background: transparent;
  text-align: left;
  font-size: 13px;
}
.item.on {
  background: color-mix(in srgb, var(--accent) 16%, transparent);
}
.item-name {
  flex: none;
}
.item-address {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 11px;
  color: var(--text-dim);
}
.item.add {
  margin-top: 4px;
  border-top: 1px solid var(--line);
  border-radius: 0 0 8px 8px;
  color: var(--text);
}
.item.add svg {
  color: var(--accent);
}
.remove {
  display: grid;
  place-items: center;
  flex: none;
  padding: 5px;
  border-color: transparent;
  background: transparent;
  color: var(--text-dim);
}
.remove svg {
  width: 14px;
  height: 14px;
}
.ask {
  flex: 1;
  padding: 10px;
  border-radius: 10px;
  border: 1px solid color-mix(in srgb, var(--bad) 45%, transparent);
  background: color-mix(in srgb, var(--bad) 10%, transparent);
}
.ask p {
  margin: 0 0 8px;
  font-size: 12px;
  line-height: 1.45;
}
.ask-buttons {
  display: flex;
  gap: 6px;
}

/* the folders */
.folders {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.folder {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 14px;
  border-color: transparent;
  background: transparent;
  font-size: 14px;
  color: var(--text-dim);
}
.folder.on {
  color: var(--text);
  background: color-mix(in srgb, var(--accent) 28%, transparent);
  border-color: color-mix(in srgb, var(--accent) 40%, transparent);
}
.folder-name {
  flex: 1;
  text-align: left;
}
.folder-count {
  font-size: 13px;
  font-variant-numeric: tabular-nums;
}

/* the pane */
.head {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 20px 24px 12px;
}
.head-words {
  min-width: 0;
}
h3 {
  margin: 0;
  font-size: 22px;
  font-weight: 600;
}
.sub {
  margin: 2px 0 0;
  font-size: 12px;
  color: var(--text-dim);
}
.sort {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 9px 16px;
  font-size: 14px;
  border-color: var(--accent);
  background: transparent;
  color: var(--text);
}
.sort svg {
  color: var(--accent);
}
.progress {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 0 24px 10px;
}
.progress-bar {
  position: relative;
  height: 3px;
  border-radius: 3px;
  overflow: hidden;
  background: color-mix(in srgb, var(--accent) 14%, transparent);
}
.progress-bar i {
  position: absolute;
  inset: 0 auto 0 0;
  width: 30%;
  border-radius: 3px;
  background: var(--accent);
  animation: slide 1.6s ease-in-out infinite;
}
@keyframes slide {
  from { transform: translateX(-100%); }
  to { transform: translateX(340%); }
}
.notice {
  margin: 0 24px 10px;
  padding: 8px 12px;
  border-radius: 10px;
  border: 1px solid color-mix(in srgb, var(--good) 40%, transparent);
  background: color-mix(in srgb, var(--good) 10%, transparent);
  font-size: 13px;
}
.notice-line {
  display: flex;
  align-items: center;
  gap: 10px;
}
.notice-error {
  margin: 4px 0 0;
  font-size: 12px;
  color: var(--warn);
}
.warn-strip {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 0 24px 10px;
  padding: 10px 14px;
  border-radius: 10px;
  border: 1px solid color-mix(in srgb, var(--warn) 45%, transparent);
  background: color-mix(in srgb, var(--warn) 9%, transparent);
  color: var(--warn);
  font-size: 13px;
  line-height: 1.45;
}
.list .warn-strip {
  margin: 14px 0 0;
}
.add-form .warn-strip {
  margin: 0;
}
.list {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: 4px 24px 18px;
}
.group {
  margin-bottom: 14px;
}
.group h4 {
  display: flex;
  align-items: center;
  gap: 14px;
  margin: 10px 0 2px;
  font-size: 12px;
  font-weight: 500;
  letter-spacing: 0.2em;
  text-transform: uppercase;
  color: var(--accent);
}
.group h4::after {
  content: '';
  flex: 1;
  height: 1px;
  background: color-mix(in srgb, var(--accent) 30%, var(--line));
}
.row {
  display: grid;
  grid-template-columns: 18px 10px minmax(110px, 0.9fr) minmax(0, 1.6fr) auto 74px;
  align-items: center;
  gap: 14px;
  padding: 11px 4px;
  border-bottom: 1px solid color-mix(in srgb, var(--line) 55%, transparent);
  font-size: 14px;
  cursor: pointer;
}
.row.plain {
  grid-template-columns: 10px minmax(110px, 0.9fr) minmax(0, 1.6fr) auto 74px;
  cursor: default;
}
.row:hover {
  background: var(--hover);
}
.row.unticked .sender {
  color: var(--text-dim);
}
.row.unread .sender {
  font-weight: 600;
}
.row input[type='checkbox'] {
  width: 16px;
  height: 16px;
  margin: 0;
  cursor: pointer;
}
.sender {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text);
}
.sender.link {
  padding: 0;
  border: 0;
  background: none;
  text-align: left;
  font-size: 14px;
}
.sender.link:hover:not(:disabled) {
  background: none;
  text-decoration: underline;
  text-decoration-color: var(--accent);
}
.reason {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-dim);
}
.tag {
  justify-self: start;
  padding: 2px 10px;
  border-radius: 999px;
  font-size: 12px;
  color: var(--text);
  background: color-mix(in srgb, var(--accent) 24%, transparent);
}
.tag-unsure,
.tag-new {
  color: var(--warn);
  background: color-mix(in srgb, var(--warn) 14%, transparent);
}
.tag-spam-like {
  color: var(--bad);
  background: color-mix(in srgb, var(--bad) 14%, transparent);
}
.tag-kept {
  color: var(--good);
  background: color-mix(in srgb, var(--good) 12%, transparent);
}
.time {
  justify-self: end;
  font-size: 13px;
  color: var(--text-dim);
  font-variant-numeric: tabular-nums;
}
.undo {
  justify-self: end;
}
.bottom {
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 18px;
  padding: 16px 24px;
  border-top: 1px solid var(--line);
}
.clean {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 11px 36px;
  font-size: 15px;
}

/* the Add form and the first visit */
.add-form {
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-width: 480px;
  padding: 0 24px 24px;
  overflow: auto;
}
.add-form label,
.colour-line {
  display: grid;
  grid-template-columns: 110px 1fr;
  align-items: center;
  gap: 12px;
  font-size: 13px;
}
.colour-line {
  grid-template-columns: 110px auto 1fr;
}
.add-form input {
  padding: 8px 10px;
  border-radius: 8px;
  border: 1px solid var(--line);
  background: color-mix(in srgb, var(--background) 55%, transparent);
  color: var(--text);
  font: inherit;
  font-size: 13px;
}
.add-form input:focus {
  outline: none;
  border-color: var(--accent);
}
.form-buttons {
  display: flex;
  gap: 8px;
}
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 14px;
  max-width: 520px;
  padding: 28px 24px;
}
.empty-state .warn-strip {
  margin: 0;
}

@media (max-width: 760px) {
  .mailbox {
    grid-template-columns: 1fr;
  }
}
</style>
