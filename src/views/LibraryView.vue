<script setup>
// LIBRARY: the member's own books (rows in their memory database; the companion's "save library"
// keeps them) and the Spiral Library (Kiyo's published books, pulled from the Portfolio by Castle
// alone, read-only; a book read whole can be kept in My books). Shelves on the left, book cards in
// the middle, the reader on the right. The bar carries the member's card: the points balance and
// the GitHub link (Knowledge as Currency, Stage 1), read from the Portfolio's /api/member/me.
import { computed, defineAsyncComponent, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import MarkdownText from '../components/MarkdownText.vue'
import TechTree from './library/TechTree.vue'
import { libraryBooks, libraryDelete, libraryRead, memberEarnings, memberGithubLink, memberGithubUnlink, memberSignIn, memberSignOut, memberStatus, spiralKeep, spiralKept, spiralRead, spiralRoom, libraryImportChatgpt, getSettings, techStar, techStarArrangement, techStarCountry } from '../api/castle.js'
import { sendEditionStar } from '../components/star.js'
import { libraryKept, libraryMine, librarySpiral, librarySpiralLoaded } from '../composables/useLibrary.js'
import { chatgptLabels, chatgptShelves, earnedLines, filterBooks, githubStep, hasEarnings, isChatgptShelf, keepState, moneyWords, pointsText, previewLine, priceOf, shelvesOf, spineColour } from '../components/library.js'
import { listen } from '@tauri-apps/api/event'

// the sky carries three.js: loaded only when Space tech is opened
const SpaceTech = defineAsyncComponent(() => import('../spacetech/SpaceTech.vue'))

const props = defineProps({
  companion: { type: String, default: 'Your companion' },
  stamp: { type: Number, default: 0 },
  // false in an edition that only looks at technology (edition.js canResearch)
  research: { type: Boolean, default: true },
  editionName: { type: String, default: '' },
  // an edition account's rooms (HOME and its list): its star goes to the sky once a session; null in the public Castle
  starRooms: { type: Array, default: null },
})

const SIDE_KEY = 'castle.library.side'
function rememberedSide() {
  try {
    const s = localStorage.getItem(SIDE_KEY)
    return ['spiral', 'tree', 'space'].includes(s) ? s : 'mine'
  } catch {
    return 'mine'
  }
}
const side = ref(rememberedSide())
watch(side, (s) => {
  try {
    localStorage.setItem(SIDE_KEY, s)
  } catch {
    // the choice still holds until Castle closes
  }
  shelf.value = ''
  open.value = null
})

// both shelves are read at start-up (composables/useLibrary.js), so the room opens full
const mine = libraryMine
const spiral = librarySpiral
const problem = ref('')
const loading = ref(false)
const shelf = ref('')
const query = ref('')
const open = ref(null) // { title, body, preview, book }
const reading = ref(false)
const asking = ref(null)
const kept = libraryKept // Spiral ref -> the edition in My books
const keeping = ref(false)
const KEEP_WORDS = { keep: 'Add to My books', kept: 'In My books', update: 'Update in My books' }
// a cover that cannot load (offline, a host Castle does not allow) shows a quiet stand-in, never a broken image
const brokenCovers = ref(new Set())
const coverShown = (b) => b.coverUrl && !brokenCovers.value.has(b.coverUrl)
function coverFailed(b) {
  brokenCovers.value = new Set([...brokenCovers.value, b.coverUrl])
}

const books = computed(() => (side.value === 'mine' ? mine.value : spiral.value.books))
const shelfLabels = computed(() => Object.fromEntries(spiral.value.shelves.map((s) => [s.key, s.label])))
const shelves = computed(() => shelvesOf(books.value, side.value === 'spiral' ? shelfLabels.value : chatgptLabels(books.value)))
// My books: the chats brought from ChatGPT stand as shelves of spines (design chatgpt-import-1); the rest stay cards
const chatgptShown = computed(() => (side.value === 'mine' ? chatgptShelves(shown.value) : []))
const cardsShown = computed(() => (side.value === 'mine' ? shown.value.filter((b) => !isChatgptShelf(b.shelf)) : shown.value))
// Import from ChatGPT: the export chosen in Castle's own dialog, read and sorted on this PC
const importing = ref(false)
const importNote = ref('')
let stopImportProgress = null
async function importChatgpt() {
  if (importing.value) return
  importing.value = true
  importNote.value = ''
  stopImportProgress = await listen('chatgpt-import-progress', (e) => {
    const { done, total, step } = e.payload ?? {}
    importNote.value = total ? `${step} - ${done} of ${total}` : String(step ?? '')
  }).catch(() => null)
  try {
    const r = await libraryImportChatgpt()
    importNote.value = r ? `${r.read} chats read: ${r.added} new, ${r.updated} updated, on ${Object.keys(r.shelves).length} ${Object.keys(r.shelves).length === 1 ? 'shelf' : 'shelves'}.` : ''
    if (r) await load()
  } catch (e) {
    importNote.value = String(e?.message ?? e)
  } finally {
    stopImportProgress?.()
    stopImportProgress = null
    importing.value = false
  }
}
const shown = computed(() => filterBooks(books.value, shelf.value, query.value))
const preview = computed(() => (open.value?.spiral ? previewLine(open.value.spiral, spiral.value.signedIn) : ''))
const keep = computed(() => (open.value?.spiral ? keepState(open.value.spiral, kept.value) : 'none'))

// which Spiral books are already in My books; without the memory database nothing is, and the
// keep itself says why
async function loadKept() {
  try {
    kept.value = await spiralKept()
  } catch {
    kept.value = {}
  }
}

async function keepBook() {
  const book = open.value?.spiral
  if (!book) return
  problem.value = ''
  keeping.value = true
  try {
    mine.value = await spiralKeep(book.ref)
    await loadKept()
  } catch (e) {
    problem.value = String(e?.message ?? e)
  } finally {
    keeping.value = false
  }
}

async function load() {
  problem.value = ''
  if (side.value === 'tree' || side.value === 'space') return // the tree and the sky read themselves
  // what start-up already read shows at once; only an empty shelf says it is loading
  loading.value = side.value === 'mine' ? !mine.value.length : !librarySpiralLoaded.value
  try {
    if (side.value === 'mine') mine.value = await libraryBooks()
    else {
      spiral.value = await spiralRoom()
      librarySpiralLoaded.value = true
      loadKept()
    }
  } catch (e) {
    problem.value = String(e?.message ?? e)
  } finally {
    loading.value = false
  }
}

async function readBook(b) {
  problem.value = ''
  reading.value = true
  try {
    if (side.value === 'mine') {
      open.value = { title: b.title, body: await libraryRead(b.id), id: b.id }
    } else {
      const book = await spiralRead(b.ref)
      open.value = { title: book.title, subtitle: book.subtitle, body: book.body, spiral: book }
    }
  } catch (e) {
    problem.value = String(e?.message ?? e)
  } finally {
    reading.value = false
  }
}

async function remove(id) {
  try {
    mine.value = await libraryDelete(id)
    asking.value = null
    if (open.value?.id === id) open.value = null
  } catch (e) {
    problem.value = String(e?.message ?? e)
  }
}

async function signIn() {
  try {
    member.value = await memberSignIn()
    await load()
    await followCard()
  } catch (e) {
    problem.value = String(e?.message ?? e)
  }
}

// The member's card on the bar: the balance and the GitHub link. Read when the room opens, on
// Refresh, after sign-in and when Castle's window gets focus back (at most once in 5 seconds), so a
// link made in the browser shows without anything else to press.
const member = ref(null)
const github = computed(() => githubStep(member.value))
const balance = computed(() => (member.value?.signedIn && member.value.card === 'active' ? pointsText(member.value.points) : ''))
const balanceTitle = computed(() => {
  const lines = earnedLines(member.value?.earned)
  return lines.length ? ['Where your points came from:', ...lines].join('\n') : 'Your points'
})
const linkTitle = computed(() => {
  const g = member.value?.github
  if (!g?.linked) return ''
  const day = (t) => (t ? new Date(t).toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' }) : '')
  const counted = g.lastCountedAt ? `counted ${day(g.lastCountedAt)}` : 'not counted yet - the Portfolio counts every night'
  return [g.linkedAt ? `Linked ${day(g.linkedAt)}` : 'Linked', counted].join(' · ')
})
// signed in as the live card says; before the first read, as the Spiral room was read
const signedIn = computed(() => (member.value ? !!member.value.signedIn : !!spiral.value.signedIn))
const signOutAsking = ref(false)
const signingOut = ref(false)
const linking = ref(false) // GitHub's page is open in the browser; ends when the card shows the link
const unlinkAsking = ref(false)
const unlinking = ref(false)
let lastRead = 0
let linkingTimer = 0

async function readCard() {
  lastRead = Date.now()
  try {
    member.value = await memberStatus()
  } catch {
    // the card stays as it was; the bar simply shows less
  }
  readEarnings()
  if (linking.value && member.value?.github?.linked) stopLinking()
  await followCard()
}

// Stage 3: the card's OWN earnings, seen only by that card; the button shows only once it has sold
const earnings = ref(null)
const earningsOpen = ref(false)
const sold = computed(() => member.value?.signedIn && member.value.card === 'active' && hasEarnings(earnings.value))
const earningRows = computed(() => [...(earnings.value?.rows ?? [])].sort((a, b) => String(b.occurredOn).localeCompare(String(a.occurredOn))))
async function readEarnings() {
  if (!member.value?.signedIn || member.value.card !== 'active') {
    earnings.value = null
    earningsOpen.value = false
    return
  }
  try {
    earnings.value = await memberEarnings()
  } catch {
    earnings.value = null // no button rather than a wrong number
  }
}
const dayWords = (d) => (d ? new Date(d).toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' }) : '')
function closeEarnings(e) {
  if (e.key === 'Escape') earningsOpen.value = false
}

// The Spiral room was read at start-up; a sign-in or sign-out since (here or in CHAT) reads it
// again, so whole books and previews follow the card.
async function followCard() {
  if (!member.value || !!member.value.signedIn === !!spiral.value.signedIn) return
  try {
    spiral.value = await spiralRoom()
    librarySpiralLoaded.value = true
    loadKept()
  } catch {
    // the Spiral side says why when it is opened
  }
}

async function signOut() {
  problem.value = ''
  signingOut.value = true
  try {
    await memberSignOut()
    signOutAsking.value = false
    unlinkAsking.value = false
    if (open.value?.spiral) open.value = null
    await readCard()
  } catch (e) {
    problem.value = String(e?.message ?? e)
  } finally {
    signingOut.value = false
  }
}

function onFocus() {
  if (Date.now() - lastRead >= 5000) readCard()
}

function stopLinking() {
  linking.value = false
  clearTimeout(linkingTimer)
}

async function linkGithub() {
  problem.value = ''
  try {
    await memberGithubLink()
    linking.value = true
    clearTimeout(linkingTimer)
    linkingTimer = setTimeout(stopLinking, 120000)
  } catch (e) {
    problem.value = String(e?.message ?? e)
  }
}

async function unlinkGithub() {
  problem.value = ''
  unlinking.value = true
  try {
    member.value = await memberGithubUnlink()
    unlinkAsking.value = false
  } catch (e) {
    problem.value = String(e?.message ?? e)
  } finally {
    unlinking.value = false
  }
}

function refresh() {
  load()
  readCard()
}

// the TECH TREE holds only technology (his word, Nov 28, E.148): it follows the card's GitHub login.
// A planet of the Space tech sky opens on the tree (his rule, Nov 28); the sky comes back to that ruler's star
const treeSky = ref(null)
const skyPlace = ref(null)
function openTree(p) {
  treeSky.value = { ruler: p.ruler, group: p.group, room: p.room ?? null, at: Date.now() }
  skyPlace.value = { galaxy: p.galaxy, ruler: p.ruler.id }
  side.value = 'tree'
}
watch(side, load)
// an edition account is a star whether or not it is a ruler: sent when the tree or the sky opens
function sendStar() {
  if (props.starRooms && member.value?.signedIn && (side.value === 'tree' || side.value === 'space')) {
    sendEditionStar(props.starRooms, { techStar, techStarCountry, techStarArrangement, getSettings }, [Intl.DateTimeFormat().resolvedOptions().locale, ...(navigator.languages ?? [])])
  }
}
watch([side, member], sendStar)
watch(() => props.stamp, load)
onMounted(() => {
  load()
  readCard()
  window.addEventListener('focus', onFocus)
  window.addEventListener('keydown', closeEarnings)
})
onBeforeUnmount(() => {
  stopImportProgress?.()
  window.removeEventListener('focus', onFocus)
  window.removeEventListener('keydown', closeEarnings)
  clearTimeout(linkingTimer)
})
</script>

<template>
  <div class="library">
    <header class="bar">
      <h2>LIBRARY</h2>
      <div class="switch" role="tablist" aria-label="Library side">
        <button role="tab" :aria-selected="side === 'mine'" :class="{ on: side === 'mine' }" @click="side = 'mine'">My books</button>
        <button role="tab" :aria-selected="side === 'spiral'" :class="{ on: side === 'spiral' }" @click="side = 'spiral'">Spiral Library</button>
        <button role="tab" :aria-selected="side === 'tree'" :class="{ on: side === 'tree' }" @click="side = 'tree'">Tech tree</button>
        <button role="tab" :aria-selected="side === 'space'" :class="{ on: side === 'space' }" @click="side = 'space'">Space tech</button>
      </div>
      <input v-model="query" class="search" type="search" placeholder="Search…" aria-label="Search the library" />
      <span v-if="side === 'mine'" class="import-chatgpt">
        <button class="primary" :disabled="importing" title="Export your chats in ChatGPT (Settings > Data controls > Export data), then choose the zip here" @click="importChatgpt">{{ importing ? 'Importing…' : 'Import from ChatGPT' }}</button>
        <span class="dim">{{ importNote || 'Stays on this computer' }}</span>
      </span>
      <span class="spacer"></span>
      <span v-if="loading" class="busy">Reading…</span>
      <span v-if="member?.signedIn" class="card-strip">
        <span v-if="balance" class="points" :title="balanceTitle">{{ balance }}</span>
        <template v-if="github === 'link'">
          <span v-if="linking" class="busy">Waiting for GitHub…</span>
          <button v-else title="Count your stars, forks and merged pull requests as points" @click="linkGithub">Link GitHub</button>
        </template>
        <template v-else-if="github === 'linked'">
          <span class="login" :title="linkTitle">@{{ member.github.login }}</span>
          <span v-if="unlinkAsking" class="ask">
            Unlink GitHub? <button class="danger" :disabled="unlinking" @click="unlinkGithub">Yes</button>
            <button :disabled="unlinking" @click="unlinkAsking = false">No</button>
          </span>
          <button v-else title="Points already counted stay on your card" @click="unlinkAsking = true">Unlink</button>
        </template>
        <button v-if="sold" :class="{ on: earningsOpen }" title="What your books have earned - only you see this" @click="earningsOpen = !earningsOpen">Earnings</button>
        <span v-if="signOutAsking" class="ask">
          Sign out? <button class="danger" :disabled="signingOut" @click="signOut">Yes</button>
          <button :disabled="signingOut" @click="signOutAsking = false">No</button>
        </span>
        <button v-else title="Sign your Library card out of Castle" @click="signOutAsking = true">Sign out</button>
      </span>
      <button v-if="side !== 'mine' && !signedIn" @click="signIn">Sign in with your Library card</button>
      <button @click="refresh">Refresh</button>
    </header>
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
    <div v-if="earningsOpen && sold" class="earnings-veil" @click.self="earningsOpen = false">
      <section class="earnings widget" aria-label="Your earnings">
        <header>
          <strong>Your earnings</strong>
          <span class="dim">Only you see this.</span>
          <button class="close" aria-label="Close" @click="earningsOpen = false">✕</button>
        </header>
        <dl class="totals">
          <div><dt>In</dt><dd>{{ moneyWords(earnings.inCents, earnings.currency) }}</dd></div>
          <div><dt>Out</dt><dd>{{ moneyWords(earnings.outCents, earnings.currency) }}</dd></div>
          <div class="left"><dt>Left</dt><dd>{{ moneyWords(earnings.leftCents, earnings.currency) }}</dd></div>
        </dl>
        <p v-for="o in earnings.other" :key="o.currency" class="other">
          Also in {{ String(o.currency).toUpperCase() }}: in {{ moneyWords(o.inCents, o.currency) }}, out {{ moneyWords(o.outCents, o.currency) }}, left {{ moneyWords(o.leftCents, o.currency) }}
        </p>
        <ol class="rows">
          <li v-for="(r, i) in earningRows" :key="i" :class="r.kind">
            <span class="day">{{ dayWords(r.occurredOn) }}</span>
            <span class="what">{{ r.category === 'refund' ? 'Refund' : 'Sale' }}</span>
            <span class="amount">{{ r.kind === 'out' ? '-' : '+' }}{{ moneyWords(r.amountCents, r.currency) }}</span>
            <span class="fee">{{ r.feeCents == null ? 'fee not known' : `fee ${moneyWords(r.feeCents, r.currency)}` }}</span>
          </li>
        </ol>
        <p v-if="!earningRows.length" class="dim">No sales yet.</p>
      </section>
    </div>

    <SpaceTech v-if="side === 'space'" :query="query" :return-to="skyPlace" :me="[member?.github?.linked ? member.github.login : '', member?.name ?? '']" @open-tree="openTree" />
    <TechTree v-else-if="side === 'tree'" :query="query" :login="member?.github?.linked ? member.github.login : ''" :name="member?.name ?? ''" :signed-in="!!member?.signedIn" :ruler="member?.ruler ?? null" :sky="treeSky" :research="research" :edition-name="editionName" @sign-in="signIn" @to-sky="side = 'space'" />
    <div v-else class="library-room">
      <nav class="shelves widget" aria-label="Shelves">
        <button v-for="s in shelves" :key="s.key" :class="{ on: shelf === s.key }" @click="shelf = s.key">
          <span>{{ s.label }}</span><span class="count">{{ s.count }}</span>
        </button>
      </nav>

      <section class="cards widget">
        <p v-if="!loading && !books.length" class="empty">
          {{ side === 'mine' ? `Your library is empty. Ask ${companion} to save something worth keeping.` : 'The Spiral Library has no books to show right now.' }}
        </p>
        <p v-else-if="!shown.length && books.length" class="empty">No book matches.</p>
        <div v-if="chatgptShown.length" class="glass-shelves">
          <section v-for="s in chatgptShown" :key="s.key" class="glass-shelf" :aria-label="s.label">
            <h4>{{ s.label }}</h4>
            <div class="spines">
              <button v-for="b in s.books" :key="b.id" class="spine" :class="{ active: open && open.id === b.id }" :style="{ '--spine': spineColour(b.title) }" :title="b.title" @click="readBook(b)">
                <span>{{ b.title }}</span>
              </button>
            </div>
          </section>
        </div>
        <div class="grid">
          <article v-for="b in cardsShown" :key="b.id ?? b.ref" class="card" :class="{ active: open && (open.id === b.id && b.id !== undefined || open.spiral?.ref === b.ref) }">
            <button class="open" @click="readBook(b)">
              <img v-if="coverShown(b)" class="cover" :src="b.coverUrl" :alt="b.title" loading="lazy" @error="coverFailed(b)" />
              <span v-else-if="b.coverUrl" class="cover stand-in" aria-hidden="true">{{ (b.title ?? '?').trim().charAt(0) }}</span>
              <span v-if="b.origin" class="badge" :title="`Kept from the Spiral Library (${b.origin})`">Spiral</span>
              <strong>{{ b.title }}</strong>
              <span v-if="b.subtitle" class="sub">{{ b.subtitle }}</span>
              <span class="line">{{ b.excerpt ?? b.summary }}</span>
              <span class="meta">
                <template v-if="side === 'mine'">{{ b.words }} words</template>
                <template v-else>{{ b.readingMinutes ? `${b.readingMinutes} min` : `${b.wordCount} words` }} · {{ priceOf(b) }}</template>
              </span>
            </button>
            <template v-if="side === 'mine'">
              <span v-if="asking === b.id" class="confirm">Delete? <button class="danger" @click="remove(b.id)">Yes</button> <button @click="asking = null">No</button></span>
              <button v-else class="delete" :aria-label="`Delete ${b.title}`" title="Delete" @click="asking = b.id">✕</button>
            </template>
          </article>
        </div>
      </section>

      <section class="reader widget" aria-live="polite">
        <p v-if="reading" class="empty">Opening…</p>
        <template v-else-if="open">
          <h3>{{ open.title }}</h3>
          <p v-if="open.subtitle" class="sub">{{ open.subtitle }}</p>
          <p v-if="preview" class="preview">{{ preview }}</p>
          <p v-if="keep !== 'none'" class="keep">
            <button :class="{ primary: keep !== 'kept' }" :disabled="keep === 'kept' || keeping" @click="keepBook">
              {{ keeping ? 'Keeping…' : KEEP_WORDS[keep] }}
            </button>
            <span v-if="keep === 'update'" class="dim">The Spiral Library has a newer edition.</span>
          </p>
          <div class="text"><MarkdownText :text="open.body" size="reader" /></div>
        </template>
        <p v-else class="empty">Choose a book to read it here.</p>
      </section>
    </div>
  </div>
</template>

<style scoped>
.library {
  position: absolute;
  inset: 24px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.widget {
  background: var(--panel-background);
  border: 1px solid var(--line);
  border-radius: 14px;
  -webkit-backdrop-filter: blur(var(--glass-blur)); backdrop-filter: blur(var(--glass-blur));
}
.bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
}
h2 {
  margin: 0;
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0.2em;
  color: var(--accent);
}
.switch {
  display: inline-flex;
  padding: 3px;
  border: 1px solid var(--line);
  border-radius: 999px;
}
.switch button {
  border: 0;
  border-radius: 999px;
  padding: 5px 16px;
}
.switch button.on {
  background: var(--accent);
  color: #07142e;
  font-weight: 600;
}
.search {
  min-width: 220px;
  padding: 7px 12px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: rgba(0, 0, 0, 0.25);
  color: var(--text);
  font: inherit;
  font-size: 13px;
}
.spacer {
  flex: 1;
}
.library-room {
  display: grid;
  grid-template-columns: 200px minmax(0, 1.2fr) minmax(0, 1fr);
  gap: 14px;
  flex: 1;
  min-height: 0;
}
.shelves,
.cards,
.reader {
  min-height: 0;
  overflow-y: auto;
  scrollbar-width: var(--scrollbar-width);
  scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);
}
.shelves {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 10px;
}
.shelves button {
  display: flex;
  justify-content: space-between;
  border: 0;
  text-align: left;
}
.shelves button.on {
  background: color-mix(in srgb, var(--accent) 22%, transparent);
  color: var(--accent);
}
.count {
  color: var(--text-dim);
  font-size: 12px;
}
.cards {
  padding: 14px;
}
.import-chatgpt {
  display: inline-flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 2px;
}
.import-chatgpt .dim {
  font-size: 11px;
  color: var(--text-dim);
}
.glass-shelves {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 16px;
  margin-bottom: 16px;
}
.glass-shelf {
  padding: 12px 14px 0;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: color-mix(in srgb, var(--panel-background) 70%, transparent);
  box-shadow: inset 0 -10px 0 color-mix(in srgb, var(--accent) 22%, transparent);
}
.glass-shelf h4 {
  margin: 0 0 10px;
  text-align: center;
  font-family: Georgia, 'Times New Roman', serif;
  font-weight: 400;
  color: var(--text);
}
.spines {
  display: flex;
  gap: 6px;
  align-items: flex-end;
  overflow-x: auto;
  padding-bottom: 12px;
}
.spine {
  flex: 0 0 auto;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 64px;
  height: 170px;
  padding: 10px 6px;
  border: 1px solid color-mix(in srgb, var(--accent) 55%, transparent);
  border-radius: 4px 4px 2px 2px;
  background: linear-gradient(90deg, rgba(0, 0, 0, 0.35), transparent 30%, transparent 70%, rgba(0, 0, 0, 0.35)), var(--spine);
  box-shadow: inset 0 6px 0 color-mix(in srgb, var(--accent) 60%, transparent), inset 0 -6px 0 color-mix(in srgb, var(--accent) 60%, transparent);
  color: #f6ecd2;
  cursor: pointer;
  transition: transform 0.15s ease;
}
.spine span {
  display: -webkit-box;
  -webkit-line-clamp: 6;
  -webkit-box-orient: vertical;
  overflow: hidden;
  font-family: Georgia, 'Times New Roman', serif;
  font-size: 12px;
  line-height: 1.25;
  text-align: center;
}
.spine:hover,
.spine.active {
  transform: translateY(-6px);
}
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
  gap: 12px;
}
.card {
  position: relative;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: color-mix(in srgb, var(--panel-background) 70%, transparent);
}
.card.active {
  border-color: var(--accent);
}
.card .open {
  display: flex;
  flex-direction: column;
  gap: 6px;
  width: 100%;
  padding: 12px;
  border: 0;
  text-align: left;
}
.cover {
  width: 100%;
  aspect-ratio: 3 / 4;
  object-fit: cover;
  border-radius: 8px;
}
.stand-in {
  display: grid;
  place-items: center;
  aspect-ratio: 4 / 3;
  border: 1px solid var(--line);
  background: linear-gradient(160deg, var(--panel-background), transparent);
  color: var(--text-dim);
  font-size: 28px;
  font-weight: 600;
}
.sub,
.line,
.meta {
  font-size: 12px;
  color: var(--text-dim);
}
.line {
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.delete {
  position: absolute;
  top: 6px;
  right: 6px;
  width: 26px;
  height: 26px;
  padding: 0;
  border-radius: 50%;
  opacity: 0;
}
.card:hover .delete,
.delete:focus-visible {
  opacity: 1;
}
.confirm {
  display: block;
  padding: 0 12px 10px;
  font-size: 13px;
}
.danger {
  border-color: color-mix(in srgb, #ff6b81 60%, var(--line));
  color: #ff9aa9;
}
.reader {
  padding: 18px 22px;
}
.reader h3 {
  margin: 0 0 4px;
  font-size: 18px;
  font-weight: 500;
}
.keep {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 10px 0;
}
.keep .primary {
  background: var(--accent);
  border-color: var(--accent);
  color: #07142e;
  font-weight: 600;
}
.keep button:disabled {
  opacity: 0.7;
  cursor: default;
}
.dim {
  font-size: 12px;
  color: var(--text-dim);
}
.badge {
  align-self: flex-start;
  padding: 1px 8px;
  border: 1px solid color-mix(in srgb, var(--accent) 60%, var(--line));
  border-radius: 999px;
  color: var(--accent);
  font-size: 11px;
  letter-spacing: 0.06em;
}
.preview {
  padding: 8px 12px;
  border: 1px solid color-mix(in srgb, var(--warn) 50%, var(--line));
  border-radius: 8px;
  color: var(--warn);
  font-size: 13px;
}
.empty {
  margin: 0;
  font-size: 13px;
  color: var(--text-dim);
}
.problem {
  margin: 0;
  font-size: 13px;
  color: var(--warn);
}
.busy {
  font-size: 13px;
  color: var(--accent);
}
.earnings-veil {
  position: absolute;
  inset: 0;
  z-index: 5;
  display: flex;
  justify-content: flex-end;
  align-items: flex-start;
  padding-top: 52px;
}
.earnings {
  width: min(460px, 100%);
  max-height: 70%;
  overflow: auto;
  padding: 16px 18px;
  box-shadow: 0 12px 40px rgba(0, 0, 0, 0.45);
}
.earnings header {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin-bottom: 12px;
}
.earnings header .close {
  margin-left: auto;
  padding: 2px 8px;
}
.totals {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 10px;
  margin: 0 0 10px;
}
.totals div {
  padding: 10px;
  border: 1px solid var(--line);
  border-radius: 10px;
}
.totals dt {
  font-size: 11px;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--text-dim);
}
.totals dd {
  margin: 4px 0 0;
  font-size: 16px;
  font-variant-numeric: tabular-nums;
}
.totals .left dd {
  color: var(--accent);
  font-weight: 600;
}
.other {
  margin: 0 0 8px;
  font-size: 12px;
  color: var(--text-dim);
}
.rows {
  list-style: none;
  margin: 0;
  padding: 0;
  font-size: 13px;
}
.rows li {
  display: grid;
  grid-template-columns: 96px 60px 1fr auto;
  gap: 8px;
  padding: 6px 0;
  border-top: 1px solid var(--line);
}
.rows .amount {
  font-variant-numeric: tabular-nums;
}
.rows li.out .amount {
  color: var(--warn);
}
.rows .fee {
  color: var(--text-dim);
  font-size: 12px;
}
.card-strip {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 3px 4px 3px 14px;
  border: 1px solid var(--line);
  border-radius: 999px;
}
.card-strip button {
  border-radius: 999px;
  padding: 4px 12px;
}
.points {
  font-size: 13px;
  font-weight: 600;
  color: var(--accent);
  font-variant-numeric: tabular-nums;
  cursor: default;
}
.login {
  font-size: 13px;
  color: var(--text);
  cursor: default;
}
.ask {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
}
button {
  padding: 6px 12px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: none;
  color: var(--text);
  font: inherit;
  font-size: 13px;
  cursor: pointer;
}
@media (max-width: 1000px) {
  .library-room { grid-template-columns: 160px minmax(0, 1fr); }
  .reader { grid-column: 1 / -1; min-height: 300px; }
}
</style>
