<script setup>
// GUIDE: the user guide inside Castle (his mix of three designs, user-manual-page-4, Dec 27 2026). A small folding list of
// chapters on the left; on the right a walkthrough - one large picture a step, with what to press, what appears and what
// to do when it does not - and under it the table of everything in that room, numbered as on the picture.
import { computed, nextTick, provide, ref, shallowRef, watch } from 'vue'
import guideText from '../../../docs/user-guide.md?raw'
import { roomIcon } from '../../roomIcons.js'
import MarkdownText from '../MarkdownText.vue'
import ModalSheet from '../ModalSheet.vue'
import { CHAPTER_ICON, ROOM_PAGE, findPage, pagesOf, plain, readGuide, searchGuide } from './guide.js'

const props = defineProps({ room: { type: String, default: '' } })
const emit = defineEmits(['close'])

const files = import.meta.glob('../../../docs/{manual,screenshots}/*.webp', { eager: true, query: '?url', import: 'default' })
const pictureOf = (src) => files[`../../../docs/${src}`] ?? ''

const chapters = readGuide(guideText)
const pages = pagesOf(chapters)
const page = shallowRef(findPage(chapters, ROOM_PAGE[props.room]) ?? pages[0])
const opened = ref(page.value.chapter.id) // the chapter unfolded in the list
// a narrow window (half a small screen) begins with the chapters folded to their icons
const folded = ref(window.innerWidth < 700)
const step = ref(0)
const zoom = ref(null)
const query = ref('')
const main = ref(null)
const found = computed(() => searchGuide(chapters, query.value))
const at = computed(() => pages.findIndex((p) => p.section === page.value.section))
const steps = computed(() => page.value.section.parts.find((p) => p.kind === 'steps')?.steps ?? [])
const now = computed(() => steps.value[step.value] ?? null)
const SAYS = [
  { key: 'press', label: 'What to press' },
  { key: 'appears', label: 'What appears' },
  { key: 'otherwise', label: 'If it does not' },
]

function show(next) {
  if (!next) return
  page.value = next
  opened.value = next.chapter.id
  step.value = 0
  query.value = ''
  nextTick(() => main.value?.scrollTo({ top: 0 }))
}
/** Enter in the search opens the first place found, and the keys go on in its page. */
function openFirst() {
  if (!found.value.length) return
  show(found.value[0])
  main.value?.focus({ preventScroll: true })
}
const toggle = (chapter) => {
  if (folded.value) {
    folded.value = false
    opened.value = chapter.id
  } else opened.value = opened.value === chapter.id ? '' : chapter.id
}
// links inside the guide open here (MarkdownText)
provide('openAnchor', (anchor) => show(findPage(chapters, anchor)))
// "4 steps" goes to the walkthrough, "#anchor" to its own place
const howLink = (how) => how.match(/^\[([^\]]+)\]\((#[^)]+)\)$/)
const close = () => (zoom.value ? (zoom.value = null) : emit('close'))
watch(step, () => (zoom.value = null))
</script>

<template>
  <ModalSheet tag="GUIDE" :title="`${page.chapter.title}${page.section.title === page.chapter.title ? '' : ` › ${page.section.title}`}`" wide @close="close">
    <template #head>
      <input v-model="query" class="find" type="search" placeholder="Search every feature" aria-label="Search the guide" maxlength="80" spellcheck="false" @keydown.enter="openFirst" />
    </template>
    <div class="guide" :class="{ folded }">
      <nav class="chapters" aria-label="Chapters">
        <ul>
          <li v-for="c in chapters" :key="c.id">
            <button type="button" class="chapter" :class="{ on: c.id === page.chapter.id }" :aria-expanded="!folded && opened === c.id" :title="c.title" @click="toggle(c)">
              <span class="turn" aria-hidden="true">›</span>
              <span class="art" aria-hidden="true" v-html="roomIcon(CHAPTER_ICON[c.number] ?? 'library')"></span>
              <span class="name">{{ c.title }}</span>
            </button>
            <ul v-if="!folded && opened === c.id" class="sections">
              <li v-for="s in c.sections" :key="s.id">
                <button type="button" :class="{ on: s === page.section }" :aria-current="s === page.section ? 'page' : undefined" @click="show({ chapter: c, section: s })">{{ s.title }}</button>
              </li>
            </ul>
          </li>
        </ul>
        <button type="button" class="fold" :title="folded ? 'Show the names' : 'Fold to icons'" :aria-label="folded ? 'Show the names' : 'Fold to icons'" @click="folded = !folded">{{ folded ? '»' : '«' }}</button>
      </nav>

      <div ref="main" class="page" tabindex="-1">
        <section v-if="query.trim()" class="results" aria-live="polite">
          <p class="count">{{ found.length ? `${found.length} ${found.length === 1 ? 'place' : 'places'}` : 'Nothing in the guide says that. Try one word.' }}</p>
          <button v-for="p in found" :key="p.section.id" type="button" class="hit" @click="show(p)"><strong>{{ p.section.title }}</strong><span>{{ p.chapter.title }}</span></button>
        </section>

        <template v-else>
          <template v-for="(part, n) in page.section.parts" :key="`${page.section.id}-${n}`">
            <div v-if="part.kind === 'steps' && now" class="walk">
              <button v-if="now.picture && pictureOf(now.picture.src)" type="button" class="picture" title="Open the picture larger" @click="zoom = now.picture"><img :src="pictureOf(now.picture.src)" :alt="now.picture.alt" /></button>
              <div class="step" aria-live="polite">
                <p class="of">STEP {{ step + 1 }} OF {{ steps.length }}</p>
                <h2>{{ now.title }}</h2>
                <template v-for="s in SAYS" :key="s.key">
                  <div v-if="now[s.key]" class="says" :class="s.key">
                    <svg viewBox="0 0 24 24" aria-hidden="true"><path v-if="s.key === 'press'" d="M9 11V5a1.5 1.5 0 0 1 3 0v5l5 1.2a2 2 0 0 1 1.5 2.3l-.8 4.5a3 3 0 0 1-3 2.5h-3a3 3 0 0 1-2.4-1.2L6 15.500a1.400 1.400 0 0 1 2.200-1.700L9 14.600z" /><path v-else-if="s.key === 'appears'" d="M4 5h16v11H4zM9 20h6M12 16v4" /><path v-else d="M12 4 21 19H3zM12 10v4M12 16.500v.5" /></svg>
                    <div><h3>{{ s.label }}</h3><MarkdownText :text="now[s.key]" size="reader" /></div>
                  </div>
                </template>
                <div class="turns">
                  <button type="button" :disabled="step === 0" @click="step -= 1">Back</button>
                  <button v-if="step < steps.length - 1" type="button" class="main" @click="step += 1">Next step</button>
                  <button v-else type="button" class="main" :disabled="at >= pages.length - 1" @click="show(pages[at + 1])">Next page</button>
                </div>
                <div class="dots"><button v-for="(s, i) in steps" :key="i" type="button" :class="{ on: i === step }" :aria-label="`Step ${i + 1}: ${s.title}`" :aria-current="i === step ? 'step' : undefined" @click="step = i"></button></div>
              </div>
            </div>

            <section v-else-if="part.kind === 'features'" class="features">
              <h2>EVERYTHING IN {{ page.section.title }}</h2>
              <table>
                <thead><tr><th>Nr</th><th>Name</th><th>What it does</th><th>How to</th></tr></thead>
                <tbody>
                  <tr v-for="row in part.rows" :key="row.name">
                    <td><span v-if="row.nr" class="nr">{{ row.nr }}</span></td>
                    <td class="named">{{ plain(row.name) }}</td>
                    <td><MarkdownText :text="row.does" /></td>
                    <td>
                      <button v-if="/^step \d+$/i.test(row.how)" type="button" class="how" @click="step = Number(row.how.slice(5)) - 1; main.scrollTo({ top: 0, behavior: 'smooth' })">{{ row.how }}</button>
                      <button v-else-if="howLink(row.how)" type="button" class="how" @click="show(findPage(chapters, howLink(row.how)[2]))">{{ howLink(row.how)[1] }}</button>
                      <span v-else class="key">{{ plain(row.how) }}</span>
                    </td>
                  </tr>
                </tbody>
              </table>
            </section>

            <button v-else-if="part.kind === 'picture' && pictureOf(part.src)" type="button" class="picture alone" title="Open the picture larger" @click="zoom = part"><img :src="pictureOf(part.src)" :alt="part.alt" /></button>
            <MarkdownText v-else-if="part.kind === 'text'" class="words" :text="part.text" size="reader" />
          </template>
          <footer v-if="!steps.length">
            <button type="button" :disabled="at <= 0" @click="show(pages[at - 1])">‹ Back</button>
            <button v-if="at < pages.length - 1" type="button" @click="show(pages[at + 1])">Next: {{ pages[at + 1].section.title }} ›</button>
          </footer>
        </template>
      </div>
      <button v-if="zoom" type="button" class="zoom" aria-label="Close the picture" @click="zoom = null"><img :src="pictureOf(zoom.src)" :alt="zoom.alt" /></button>
    </div>
  </ModalSheet>
</template>

<style scoped>
.guide { --gold: #ffd166; position: relative; display: grid; grid-template-columns: 220px minmax(0, 1fr); height: 100%; min-height: 0; }
.guide.folded { grid-template-columns: 58px minmax(0, 1fr); }
button { border: 1px solid var(--line); border-radius: 10px; background: none; color: var(--text); font: inherit; cursor: pointer; }
button:hover:not(:disabled) { border-color: color-mix(in srgb, var(--accent) 45%, var(--line)); }
button:focus-visible, .find:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
button:disabled { opacity: 0.45; cursor: default; }
h2, h3, p, ul { margin: 0; padding: 0; }
ul { list-style: none; }
.find { width: min(340px, 34vw); padding: 7px 12px; border: 1px solid var(--line); border-radius: 10px; background: var(--panel-background); color: var(--text); font: inherit; font-size: 13px; }

/* the small folding list */
.chapters { display: flex; flex-direction: column; min-height: 0; padding: 10px 6px 8px 10px; border-right: 1px solid var(--line); }
.chapters > ul { flex: 1; min-height: 0; overflow-y: auto; scrollbar-width: var(--scrollbar-width); scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track); }
.chapters button { border-color: transparent; text-align: left; }
.chapter { display: flex; align-items: center; gap: 8px; width: 100%; padding: 5px 6px; font-size: 12.5px; }
.chapter.on { color: var(--accent); }
.turn { flex: none; width: 8px; color: var(--text-dim); transition: transform 0.15s; }
.chapter[aria-expanded='true'] .turn { transform: rotate(90deg); }
.art { flex: none; width: 17px; height: 17px; color: var(--accent); }
.art :deep(svg) { display: block; width: 100%; height: 100%; }
.chapter .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.folded .name, .folded .turn { display: none; }
.folded .chapter { justify-content: center; padding: 7px 0; }
.sections { margin: 2px 0 6px 27px; }
.sections button { width: 100%; padding: 4px 8px; border-radius: 7px; color: var(--text-dim); font-size: 12px; line-height: 1.35; }
.sections button.on { background: color-mix(in srgb, var(--accent) 24%, transparent); color: var(--text); }
.fold { align-self: flex-start; width: 34px; color: var(--text-dim); text-align: center !important; }

/* the page */
.page:focus { outline: none; }
.page { min-height: 0; overflow-y: auto; padding: 18px 24px 22px; scrollbar-width: var(--scrollbar-width); scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track); }
.page > * + * { margin-top: 18px; }
.words { max-width: 78ch; }
/* a page to read: room between its paragraphs, lists and headings */
.words :deep(.p + .p), .words :deep(.item + .p), .words :deep(.table-wrap), .words :deep(.table-wrap + .p) { margin-top: 13px; }
.walk { display: grid; grid-template-columns: minmax(0, 1.9fr) minmax(250px, 1fr); gap: 18px; align-items: start; }
.picture { display: block; padding: 0; overflow: hidden; border-color: var(--accent); border-radius: 12px; box-shadow: 0 0 22px color-mix(in srgb, var(--accent) 25%, transparent); cursor: zoom-in; }
.picture img { display: block; width: 100%; }
.picture.alone { max-width: 820px; }
.step { display: flex; flex-direction: column; gap: 10px; }
.of { font-size: 11px; letter-spacing: 0.16em; color: var(--text-dim); }
.step h2 { font-size: 21px; font-weight: 600; line-height: 1.25; }
.says { display: flex; gap: 12px; padding: 10px 12px; border: 1px solid var(--line); border-radius: 12px; }
.says svg { flex: none; width: 24px; height: 24px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linejoin: round; stroke-linecap: round; }
.says h3 { font-size: 13px; font-weight: 600; }
.says :deep(.md) { font-size: 13px; color: var(--text-dim); }
.says.otherwise { border-color: color-mix(in srgb, var(--gold) 70%, transparent); background: color-mix(in srgb, var(--gold) 9%, transparent); }
.says.otherwise svg, .says.otherwise h3 { color: var(--gold); }
.turns { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
.turns button, footer button { padding: 8px 14px; }
.main { background: color-mix(in srgb, var(--accent) 25%, transparent); }
.dots { display: flex; justify-content: center; gap: 10px; }
.dots button { width: 11px; height: 11px; padding: 0; border-color: var(--text-dim); border-radius: 50%; }
.dots button.on { border-color: var(--accent); background: var(--accent); }

.features { border: 1px solid var(--line); border-radius: 14px; overflow: hidden; }
.features h2 { padding: 10px 16px; border-bottom: 1px solid var(--line); font-size: 13px; font-weight: 500; letter-spacing: 0.18em; color: var(--accent); text-transform: uppercase; }
table { width: 100%; border-collapse: collapse; font-size: 13px; }
th { padding: 7px 14px; color: var(--text-dim); font-size: 11.5px; font-weight: 500; text-align: left; }
td { padding: 7px 14px; border-top: 1px solid var(--line); vertical-align: middle; }
td :deep(.md) { font-size: 13px; }
.named { font-weight: 600; white-space: nowrap; }
.nr { display: inline-grid; place-items: center; width: 24px; height: 24px; border: 2px solid var(--gold); border-radius: 50%; color: var(--gold); font-size: 12px; font-weight: 700; }
.how { padding: 3px 12px; border-radius: 999px; font-size: 12px; white-space: nowrap; }
.key { color: var(--text-dim); white-space: nowrap; }

footer { display: flex; justify-content: space-between; gap: 12px; padding-top: 8px; }
.results { display: flex; flex-direction: column; gap: 8px; }
.count { color: var(--text-dim); }
.hit { display: flex; justify-content: space-between; gap: 16px; padding: 10px 14px; text-align: left; }
.hit span { color: var(--text-dim); }
.zoom { position: absolute; inset: 0; z-index: 3; display: grid; place-items: center; padding: 14px; border: 0; border-radius: 0; background: rgba(4, 7, 20, 0.92); cursor: zoom-out; }
.zoom img { max-width: 100%; max-height: 100%; min-height: 0; border-radius: 10px; }

@media (max-width: 1000px) {
  .walk { grid-template-columns: minmax(0, 1fr); }
  .guide:not(.folded) { grid-template-columns: 170px minmax(0, 1fr); }
}
</style>
