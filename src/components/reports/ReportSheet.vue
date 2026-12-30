<script setup>
// The writing page: what the member tells us on the left, and on the right what everyone will see on
// GitHub, word for word (made by reports.rs, the same words that go). A picture of the room goes along only
// when the member adds it, and any part of it can be blurred first.
import { computed, onMounted, ref, toRefs, watch } from 'vue'
import { openUrl, reportPreview, reportSend } from '../../api/castle.js'
import GlassSelect from '../GlassSelect.vue'
import MarkdownText from '../MarkdownText.vue'
import MarkupSheet from '../MarkupSheet.vue'
import ModalSheet from '../ModalSheet.vue'
import SettingSwitch from '../settings/SettingSwitch.vue'
import GitHubDoor from './GitHubDoor.vue'
import { KINDS, fitted, sentLine } from './reports.js'
import { choose, load, openReports, store } from './store.js'
import './reports.css'

const props = defineProps({
  room: { type: String, default: '' },
  rooms: { type: Array, default: () => [] },
})
const emit = defineEmits(['close'])

const { kind, happened, expected } = toRefs(store.draft)
const where = ref(props.room)
const draft = ref({ title: '', body: '' })
const original = ref('')
const picture = ref('')
const marks = ref([])
const marking = ref(false)
const busy = ref(false)
const problem = ref('')
const sent = ref(null)
const file = ref(null)

const now = computed(() => KINDS.find((k) => k.id === kind.value))
const wish = computed(() => ({ kind: kind.value, happened: happened.value, expected: kind.value === 'problem' ? expected.value : '', room: where.value }))
const places = computed(() => [{ value: '', label: 'No room in particular' }, ...[...new Set([props.room, ...props.rooms].filter(Boolean))].map((r) => ({ value: r, label: r }))])

let timer
let asked = 0
async function preview() {
  const mine = ++asked
  try {
    const next = await reportPreview(wish.value)
    if (mine === asked) draft.value = next
  } catch (reason) {
    problem.value = String(reason)
  }
}
watch(wish, () => {
  clearTimeout(timer)
  timer = setTimeout(preview, 200)
})
onMounted(preview)

function add(url) {
  original.value = url
  picture.value = url
  marks.value = []
}
// drawn anew: a chosen picture leaves the place and the camera written in it behind
async function chosen(event) {
  const from = event.target.files?.[0]
  event.target.value = ''
  if (!from) return
  try {
    const image = await createImageBitmap(from)
    const canvas = Object.assign(document.createElement('canvas'), fitted(image.width, image.height))
    canvas.getContext('2d').drawImage(image, 0, 0, canvas.width, canvas.height)
    add(canvas.toDataURL('image/png'))
  } catch {
    problem.value = 'That picture could not be read.'
  }
}
async function marked(ops, dataUrl) {
  marks.value = ops
  picture.value = dataUrl
}

async function send() {
  busy.value = true
  problem.value = ''
  try {
    sent.value = await reportSend(wish.value, picture.value || null)
    Object.assign(store.draft, { kind: 'problem', happened: '', expected: '' })
    await load()
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <ModalSheet wide tag="REPORT" title="Report a problem" @close="emit('close')">
    <div v-if="sent" class="rp done" role="status">
      <h2>{{ sentLine(sent) }}</h2>
      <p v-if="sent.number" class="quiet">You see here when we have looked at it, and what we answered.</p>
      <GitHubDoor v-else />
      <div class="row">
        <button v-if="sent.url" type="button" @click="openUrl(sent.url)">See it on GitHub</button>
        <button type="button" @click="openReports(sent.id)">My reports</button>
        <button type="button" class="primary" @click="emit('close')">Close</button>
      </div>
    </div>
    <div v-else class="rp writer">
      <div class="columns">
        <form class="write" @submit.prevent="send">
          <div class="kinds" role="group" aria-label="What is it?">
            <button v-for="k in KINDS" :key="k.id" type="button" :class="{ primary: kind === k.id }" :aria-pressed="kind === k.id" @click="kind = k.id">{{ k.label }}</button>
          </div>
          <label>{{ now.asks }}
            <textarea v-model="happened" rows="4" maxlength="4000" :placeholder="now.hint"></textarea>
          </label>
          <label v-if="kind === 'problem'">What did you expect?
            <textarea v-model="expected" rows="2" maxlength="4000" placeholder="It goes on playing."></textarea>
          </label>
          <div class="field">
            <span>Room</span>
            <GlassSelect v-model="where" :options="places" aria-label="Room" />
          </div>
          <div class="field picture">
            <span>Picture</span>
            <div v-if="picture" class="shown">
              <img :src="picture" alt="The picture that goes along" />
              <div class="row">
                <button type="button" @click="marking = true">Blur a part</button>
                <button type="button" @click="add('')">Take it out</button>
              </div>
            </div>
            <div v-else class="row">
              <button v-if="store.picture" type="button" @click="add(store.picture)">Add a picture of {{ room || 'this room' }}</button>
              <button type="button" @click="file.click()">Choose a picture</button>
              <input ref="file" type="file" accept="image/*" hidden @change="chosen" />
            </div>
            <p v-if="picture" class="quiet">Everyone can see it. Blur names, talks and anything of your own.</p>
          </div>
        </form>
        <section class="seen" aria-label="What everyone will see on GitHub">
          <GitHubDoor />
          <h3>WHAT EVERYONE WILL SEE ON GITHUB</h3>
          <article class="issue">
            <header><span class="open">Open</span> <strong>{{ draft.title || 'Your words come here' }}</strong></header>
            <MarkdownText :text="draft.body" size="reader" />
            <img v-if="picture" :src="picture" alt="" />
          </article>
          <p class="good">✓ Names, folders, emails and keys are taken out of your words</p>
        </section>
      </div>
      <footer>
        <span class="itself">
          <SettingSwitch :model-value="store.mode === 'itself'" label="Send problems by itself" @update:model-value="(on) => choose(on ? 'itself' : 'ask').catch(() => {})" />
          Send problems by itself
        </span>
        <span v-if="problem" class="bad" role="alert">{{ problem }}</span>
        <span class="space"></span>
        <button type="button" @click="emit('close')">Cancel</button>
        <button type="button" class="primary" :disabled="busy || !draft.title" @click="send">{{ busy ? 'Sending…' : 'Send to GitHub' }}</button>
      </footer>
    </div>
  </ModalSheet>
  <MarkupSheet v-if="marking" name="Your picture" first="blur" :src="original" :ops="marks" :save="marked" @close="marking = false" />
</template>

<style scoped>
.writer {
  display: flex;
  flex-direction: column;
  height: 100%;
}
.columns {
  display: grid;
  grid-template-columns: 1fr 1fr;
  flex: 1;
  min-height: 0;
}
.write,
.seen {
  display: flex;
  flex-direction: column;
  gap: 16px;
  overflow-y: auto;
  padding: 22px 26px;
}
.seen {
  border-left: 1px solid var(--line);
}
.kinds,
.row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.kinds button {
  border-radius: 999px;
}
label,
.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
textarea {
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--widget-background);
  color: var(--text);
  font: inherit;
  resize: vertical;
}
textarea:focus-visible {
  outline: 2px solid var(--accent);
}
.shown img {
  display: block;
  max-width: 100%;
  max-height: 240px;
  margin-bottom: 10px;
  border: 1px solid var(--line);
  border-radius: 10px;
}
.picture p {
  margin: 2px 0 0;
  font-size: 12.5px;
}
.issue {
  padding: 16px 18px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: var(--widget-background);
  overflow-wrap: anywhere;
}
.issue header {
  margin-bottom: 10px;
  font-size: 15px;
}
.issue img {
  margin-top: 12px;
  max-width: 100%;
  border-radius: 8px;
}
.open {
  display: inline-block;
  margin-right: 8px;
  padding: 1px 10px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--good) 28%, transparent);
  color: var(--good);
  font-size: 12px;
}
.seen > .good {
  margin: 0;
}
footer {
  display: flex;
  flex: none;
  align-items: center;
  gap: 12px;
  padding: 14px 26px;
  border-top: 1px solid var(--line);
}
.itself {
  display: flex;
  align-items: center;
  gap: 10px;
}
.space {
  flex: 1;
}
.done {
  display: flex;
  flex-direction: column;
  gap: 18px;
  max-width: 640px;
  margin: 8vh auto 0;
  padding: 0 24px;
}
.done h2 {
  margin: 0;
  font-size: 20px;
  font-weight: 600;
}
.done p {
  margin: 0;
}
@media (max-width: 1000px) {
  .columns {
    display: block;
    overflow-y: auto;
  }
  .write,
  .seen {
    overflow: visible;
  }
  .seen {
    border-top: 1px solid var(--line);
    border-left: 0;
  }
}
</style>
