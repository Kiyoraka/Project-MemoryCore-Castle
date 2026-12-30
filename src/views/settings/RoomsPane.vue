<script setup>
// Settings > Rooms: the rooms that can be switched off, the top bar's pins, the Browser, look and tabs, and the Neural Link.
// Cut from SettingsView.vue (Shard): the page's shared state comes through SETTINGS_PAGE.
import { computed, inject, onMounted, ref, watch } from 'vue'
import { DEFAULT_PINS, builtInGroupOf, groupOfRoom, groupsOf, pinRows, setPinned } from '../../launcher.js'
import GlassSelect from '../../components/GlassSelect.vue'
import SettingGroup from '../../components/settings/SettingGroup.vue'
import SettingRow from '../../components/settings/SettingRow.vue'
import SettingSwitch from '../../components/settings/SettingSwitch.vue'
import SettingChoice from '../../components/settings/SettingChoice.vue'
import SettingConfirm from '../../components/settings/SettingConfirm.vue'
import { valueOf } from '../../components/settings/settingsDefaults.js'
import { DIARY_LOOKS, lookOf } from '../../components/diaryviews.js'
import { PROFILE_LOOKS, profileLookOf } from '../profile/profile.js'
import { linkView, browserClear, browserWelcomeReopen, chooseFolder, vaultForget, vaultList, packsList, packInstall, packRemove, packClearSettings, packsCarried, packInstallCarried, packsShelf, packInstallShelf, packResearchShelf, techStarArrangement } from '../../api/castle.js'
import { starArrangement } from '../../components/star.js'
import { downloadable } from './roomslibrary.js'
import { NEVER, PERMISSION_WORDS } from '../../packs/permissions.js'
import { SETTINGS_PAGE } from './settingsPage.js'
import { isMac } from '../../platform.js'
import RoomsLibrary from './RoomsLibrary.vue'
import { panelAfterPin } from '../../components/settings/browserpanel.js'
import { browserAdsState, browserAdsForget, browserCloseAll } from '../../api/castle.js'
import { badSite, adsLine, learnedLine, ownLines, ownText, sameList } from '../../components/settings/browserads.js'

const { settings, locked, saving, saveRow, rows, companionLabel, words, emit } = inject(SETTINGS_PAGE)
// which tab of the Rooms section shows this pane: library (rooms and packs), groups, look, link
const props = defineProps({ part: { type: String, default: 'library' } })

// Settings > Rooms > BROWSER > Saved passwords: sites and usernames only, never a password
const vault = ref([])
const link = ref(null)

// ---------- Rooms ----------

async function readLink() {
  link.value = await linkView().catch(() => null)
}

async function switchLink(row, patch) {
  await saveRow(row, patch)
  await readLink()
}

// Settings > Rooms > BROWSER > Download folder: the member's own pick, kept for every new download
async function changeDownloadsFolder() {
  const path = await chooseFolder('Choose the download folder')
  if (path) await saveRow('downloads-folder', { downloadsFolder: path }).catch(() => {})
}

// The rooms that can be switched off (HOME always stays), in two groups of at most seven.
const ROOM_GROUPS = [
  {
    id: 'your-rooms',
    title: 'Your rooms',
    rooms: [
      { id: 'theme', label: 'THEME' },
      // the Start-menu apps room: id `apps`, label DESKTOP (APPS is for the room launcher, id `launcher`)
      { id: 'apps', label: 'DESKTOP' },
      { id: 'myprofile', label: 'MY PROFILE' },
      { id: 'diary', label: 'DIARY' },
      { id: 'projects', label: 'PROJECTS' },
      { id: 'library', label: 'LIBRARY', line: 'Off at first: your own books and the Spiral Library.', tip: 'Off to begin with: turn it on for your own books (kept in your memory database) and the Spiral Library.' },
      { id: 'appearance', label: 'APPEARANCE' },
    ],
  },
  {
    id: 'make-rooms',
    title: 'Make and play',
    rooms: [
      { id: 'studio', label: 'STUDIO' },
      { id: 'photo', label: 'PHOTO', line: 'A basic photo editor with your companion.', tip: 'PHOTO is a basic photo editor: layers, eight adjustments, selections, a brush, a clone stamp and text, with your companion in the chat bar. Version 1 is basic (no RAW, PSD or CMYK). Redrawing edits (Remove background, Replace sky, Erase, Generate layer) use your image credit; everything else is free and instant. Pictures are saved in your memory folder under media-generation/photo/.' },
      { id: 'music', label: 'MUSIC STUDIO', line: 'Make whole songs with your companion. Off ends its session; your songs stay.', tip: 'MUSIC STUDIO makes whole songs with your companion in six steps: SEED, DRAFT, SING, FIX, DRESS and FINISH. Every control on the page is one your companion can use from the chat too. Singing, re-singing, stems, sounds, WAV, cover art and video use your own sunoapi.org key (Settings > Keys); your companion says the cost and waits for your yes first. Songs are saved in your memory folder under music/, so they show in STUDIO too. Off ends its session; your songs stay.' },
      { id: 'story', label: 'STORY', line: 'Off ends the story session. Its files stay.', tip: 'Turning STORY off ends the story session. Its files stay.' },
      { id: 'world', label: 'WORLD', line: 'Off closes the world screens. Its files stay.', tip: 'Turning WORLD off closes the world screens. Its files stay.' },
      { id: 'chat', label: 'CHAT', line: 'Off stops reading the room. Its files stay.', tip: 'Turning CHAT off stops reading the room. Its files stay.' },
      { id: 'market', label: 'MARKET' },
      { id: 'dev', label: 'DEV' },
      { id: 'command', label: 'COMMAND', line: 'Off at first: your other computers that run a node.', tip: 'Off to begin with: COMMAND lists your other computers that run a node, with their machine numbers and conversations, and lets you wake your companion there. Each node\'s key is kept in Windows Credential Manager and sent only to that node.' },
      { id: 'scriptorium', label: 'SCRIPTORIUM', line: 'Off at first: writing - tier 1.', tip: 'Off to begin with: SCRIPTORIUM is your own office - documents, sheets, slides and PDFs - with your companion beside the page. .docx, .xlsx, .pptx, .csv and .pdf files open, are written by hand or by chat and save in their own shape; sheets calculate, slides play as a show, PDF forms fill and locked PDFs open. More grows with each step. Your documents never leave this computer. Off ends its session.' },
      { id: 'automations', label: 'AUTOMATIONS', line: 'Off at first: private briefings on your schedule.', tip: 'Jobs run while Castle is open. New jobs start switched off. Pause all stops new runs and delivery.' },
      { id: 'calendar', label: 'CALENDAR', line: 'Off at first: everything with a date on one page.', tip: 'Off to begin with: CALENDAR shows your reminders, project tasks, diary pages and automation runs by date. It only shows them; each is changed where it lives.' },
      { id: 'finance', label: 'FINANCE', line: 'Off at first: receipts your companion reads, kept on this computer only.', tip: 'Off to begin with: drop receipt pictures on FINANCE or send them to your companion from your phone. Your companion reads each one and proposes it; nothing is kept until you press Keep. Your receipts never leave this computer.' },
      { id: 'messaging', label: 'MESSAGING', line: 'Off at first: text your companion from Telegram, Discord or WhatsApp.', tip: 'Off to begin with: MESSAGING lets you text your companion from Telegram, Discord or WhatsApp. Each platform is set up on its own card in the room.' },
      { id: 'worldsmith', label: 'WORLDSMITH', line: 'Off at first: your companion finds the numbers in your own offline single-player games.', tip: 'Off to begin with: WORLDSMITH reads a screenshot of your own offline single-player game and helps you change its numbers. Its small helper is downloaded only when you press Get it; online and anti-cheat games are always refused. Off ends its session and lets the game go.' },
    ],
  },
]
// Pins: which rooms sit in the top bar beside HOME and APPS (the room launcher). Every tile in APPS can be
// pinned, also the ones that cannot be switched off (the BROWSER and ARTIFACTS window tiles), and a pin
// switched here keeps the pins made on the tiles.
const PIN_ONLY = [
  { id: 'browser', label: 'BROWSER', line: 'The web, inside Castle.' },
  { id: 'artifacts', label: 'ARTIFACTS', line: 'The pages your companion makes.' },
]
const pinnable = computed(() => pinRows(Object.fromEntries([...ROOM_GROUPS.flatMap((g) => g.rooms), ...PIN_ONLY].map((r) => [r.id, r.label]))))
const pinnedNow = computed(() => settings.value?.pinnedRooms ?? DEFAULT_PINS)
// BROWSER's fold-out panel: the chevron opens it, and pinning BROWSER opens it by itself
const browserPanel = ref(false)
// Block ads: Castle's own word on what it learned and what it refused (browser_ads_state)
const ads = ref(null)
function readAds() {
  return browserAdsState().then((state) => (ads.value = state)).catch(() => {})
}
function forgetAds() {
  return rows.run('browser-block-ads', async () => { ads.value = await browserAdsForget() }).catch(() => {})
}
// the member's two lists, written one site per line and saved by their own button
const adsBlockDraft = ref('')
const adsAllowDraft = ref('')
watch(() => valueOf(settings.value, 'browserAdsBlock'), (list) => (adsBlockDraft.value = ownText(list)), { immediate: true })
watch(() => valueOf(settings.value, 'browserAdsAllow'), (list) => (adsAllowDraft.value = ownText(list)), { immediate: true })
const adsBlockChanged = computed(() => !sameList(ownLines(adsBlockDraft.value), valueOf(settings.value, 'browserAdsBlock')))
// the member's own search sites, one per line
const sitesDraft = ref('')
watch(() => valueOf(settings.value, 'browserSearchSites'), (list) => (sitesDraft.value = ownText(list)), { immediate: true })
const sitesChanged = computed(() => !sameList(ownLines(sitesDraft.value), valueOf(settings.value, 'browserSearchSites')))
const siteWrong = computed(() => badSite(ownLines(sitesDraft.value)))
const adsAllowChanged = computed(() => !sameList(ownLines(adsAllowDraft.value), valueOf(settings.value, 'browserAdsAllow')))
function setPin(id, on) {
  if (id === 'browser') browserPanel.value = panelAfterPin(pinnedNow.value.includes('browser'), on, browserPanel.value)
  return saveRow('pins', { pinnedRooms: setPinned(pinnedNow.value, id, on, pinnable.value.map((r) => r.id)) })
}
const roomsNote = 'Remove takes the room out of your Castle and stops everything it runs. Your things in it stay, and adding it back finds them. HOME, APPS and Settings always stay.'

// the Library's popup already removed or added the rooms (rooms_set): take the new map in
function roomsChanged(rooms) {
  settings.value = { ...settings.value, rooms }
  emit('saved')
}

// Packs (the loader): rooms that came as their own sealed bundles. His own packs only for now: a
// developer build alone installs one, from its folder.
const DEV = import.meta.env.DEV
const packs = ref([])
const packNote = ref('')
const packAsking = ref('')
const carriedHere = ref([])
const shelf = ref([])
const shelfNote = ref('')
const carried = computed(() => downloadable(shelf.value, carriedHere.value))
const installingCarried = ref('')
async function readDownloadable() {
  carriedHere.value = await packsCarried().catch(() => [])
  shelfNote.value = ''
  shelf.value = await packsShelf().catch((e) => ((shelfNote.value = String(e?.message ?? e)), []))
}
async function readPacks() {
  packs.value = await packsList().catch(() => [])
  await readDownloadable()
}
// from the Portfolio's shelf: install (owned or free), or research for points first, then install
async function fromShelf(id, research) {
  installingCarried.value = id
  packNote.value = ''
  try {
    packs.value = await (research ? packResearchShelf(id) : packInstallShelf(id))
    const p = packs.value.find((x) => x.id === id)
    packNote.value = p ? `${p.name} ${p.version} is installed. Its room is in APPS.` : ''
    await readDownloadable()
    packsChanged()
  } catch (e) {
    packNote.value = String(e?.message ?? e)
  } finally {
    installingCarried.value = ''
  }
}
// a room Castle carries, installed or updated from the library
async function installCarried(id) {
  installingCarried.value = id
  packNote.value = ''
  try {
    packs.value = await packInstallCarried(id)
    const p = packs.value.find((x) => x.id === id)
    packNote.value = p ? `${p.name} ${p.version} is installed. Its room is in APPS.` : ''
    await readDownloadable()
    packsChanged()
  } catch (e) {
    packNote.value = String(e?.message ?? e)
  } finally {
    installingCarried.value = ''
  }
}
function packsChanged() {
  window.dispatchEvent(new Event('castle-packs-changed'))
}
async function installPack() {
  packNote.value = ''
  const folder = await chooseFolder('Choose the pack folder (the one with pack.json)').catch(() => null)
  if (!folder) return
  try {
    const p = await packInstall(folder)
    packNote.value = `${p.name} ${p.version} is installed. Its room is in APPS.`
    await readPacks()
    packsChanged()
  } catch (e) {
    packNote.value = String(e?.message ?? e)
  }
}
async function removePack(id, removeData = false) {
  packAsking.value = ''
  packNote.value = ''
  packs.value = await packRemove(id, removeData).catch((e) => ((packNote.value = String(e?.message ?? e)), packs.value))
  await readDownloadable()
  packsChanged()
}
async function clearPack(id) {
  await packClearSettings(id).then(() => (packNote.value = 'Its settings were cleared.')).catch((e) => (packNote.value = String(e?.message ?? e)))
}
const permissionWords = (list) => (list ?? []).map((p) => PERMISSION_WORDS[p] ?? p).join('; ')

// Groups (his castle, his rule): how APPS orders the rooms, and - for a ruler - the groups of their sky.
// Arranged nothing: Castle's five groups. The first change starts from those five, so nothing jumps.
const EMPTY_GROUPS = { groups: [], rooms: {}, hidden: [] }
const arrangement = computed(() => settings.value?.roomGroups ?? EMPTY_GROUPS)
const arranged = computed(() => (arrangement.value.groups ?? []).length > 0)
const shownGroups = computed(() => groupsOf(arrangement.value))
const groupRoomsList = computed(() => {
  const seen = new Set()
  return [...ROOM_GROUPS.flatMap((g) => g.rooms), ...PIN_ONLY, ...packs.value.map((p) => ({ id: `pack-${p.id}`, label: (p.room?.label || p.name).toUpperCase(), group: p.room?.group }))].filter((r) => !seen.has(r.id) && seen.add(r.id))
})
const groupChoices = computed(() => [...shownGroups.value.map((g) => ({ value: g.id, label: g.label })), { value: '', label: 'More' }])
const newGroupName = ref('')
function startingPoint() {
  if (arranged.value) return { groups: [...arrangement.value.groups], rooms: { ...arrangement.value.rooms }, hidden: [...(arrangement.value.hidden ?? [])] }
  const rooms = {}
  for (const r of groupRoomsList.value) {
    const g = builtInGroupOf(r.id) || r.group
    if (g) rooms[r.id] = g
  }
  return { groups: shownGroups.value.map((g) => ({ ...g })), rooms, hidden: [] }
}
// the sky shows the ruler's own groups (Stage 5): sent with each save; a member who is not a star gets nothing back
async function saveGroups(next) {
  const saved = await saveRow('room-groups', { roomGroups: next })
  techStarArrangement(starArrangement(next, packs.value.map((p) => ({ id: `pack-${p.id}`, label: p.room?.label || p.name, group: p.room?.group })))).catch(() => {})
  return saved
}
function moveRoom(roomId, groupId) {
  const next = startingPoint()
  if (groupId) next.rooms[roomId] = groupId
  else delete next.rooms[roomId]
  return saveGroups(next)
}
function renameGroup(id, label) {
  const name = String(label ?? '').trim()
  if (!name) return
  const next = startingPoint()
  next.groups = next.groups.map((g) => (g.id === id ? { ...g, label: name.slice(0, 24) } : g))
  return saveGroups(next)
}
function addGroup() {
  const name = newGroupName.value.trim()
  if (!name) return
  const next = startingPoint()
  let id = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'group'
  while (next.groups.some((g) => g.id === id)) id = `${id}-2`
  next.groups.push({ id, label: name.slice(0, 24) })
  newGroupName.value = ''
  return saveGroups(next)
}
function removeGroup(id) {
  const next = startingPoint()
  next.groups = next.groups.filter((g) => g.id !== id)
  for (const [room, g] of Object.entries(next.rooms)) if (g === id) delete next.rooms[room]
  next.hidden = next.hidden.filter((h) => h !== id)
  return saveGroups(next.groups.length ? next : EMPTY_GROUPS)
}
const isHidden = (id) => (arrangement.value.hidden ?? []).includes(id)
function hideFromSky(id, hide) {
  const next = startingPoint()
  next.hidden = hide ? [...new Set([...next.hidden, id])] : next.hidden.filter((h) => h !== id)
  return saveGroups(next)
}

onMounted(async () => {
  readPacks()
  vaultList().then((list) => (vault.value = list)).catch(() => {})
  readAds()
  await readLink()
})
</script>

<template>
  <SettingGroup v-if="props.part === 'library'" id="library" title="Your rooms" free>
    <RoomsLibrary
      :built-in="[...ROOM_GROUPS.flatMap((g) => g.rooms), ...PIN_ONLY]"
      :packs="packs"
      :rooms="settings.rooms ?? {}"
      :locked="locked"
      :dev="DEV"
      :note="packNote || shelfNote"
      :permission-words="permissionWords"
      @rooms-changed="roomsChanged"
      @remove="removePack"
      @clear="clearPack"
      @install="installPack"
      :carried="carried"
      :installing="installingCarried"
      @install-carried="installCarried"
      @install-shelf="(id) => fromShelf(id, false)"
      @research-shelf="(id) => fromShelf(id, true)"
    >
      <template #extra="{ entry }">
        <SettingRow v-if="entry?.id === 'scriptorium'" id="scriptorium-layout" label="Layout" description="Classic: a ribbon over the page and the chat on the right. Studio: an icon rail, an inspector and the chat along the bottom.">
          <SettingChoice :model-value="valueOf(settings, 'scriptoriumLayout')" :options="[{ value: 'classic', label: 'Classic' }, { value: 'studio', label: 'Studio' }]" label="Layout" :disabled="locked" @update:model-value="(v) => saveRow('scriptorium-layout', { scriptoriumLayout: v })" />
        </SettingRow>
      </template>
    </RoomsLibrary>
  </SettingGroup>

  <SettingGroup v-if="props.part === 'groups'" id="groups" title="Groups" note="How APPS orders your rooms - your Castle, your rule. When you are a ruler, these groups are what your star shows in SPACE TECH; a group or a room you hide shows there dark and unnamed.">
    <SettingRow v-for="g in shownGroups" :id="`group-${g.id}`" :key="g.id" :label="g.label">
      <input class="group-name" :value="g.label" :aria-label="`Name of ${g.label}`" maxlength="24" :disabled="locked" @change="(e) => renameGroup(g.id, e.target.value)" />
      <SettingSwitch :model-value="isHidden(g.id)" label="Hide from my sky" :disabled="locked" @update:model-value="(on) => hideFromSky(g.id, on)" />
      <button :disabled="locked || shownGroups.length < 2" title="Its rooms go back to where Castle would put them" @click="removeGroup(g.id)">Remove</button>
    </SettingRow>
    <SettingRow id="group-add" label="A new group">
      <input v-model="newGroupName" class="group-name" placeholder="Its name" maxlength="24" aria-label="New group's name" :disabled="locked" @keydown.enter="addGroup" />
      <button :disabled="locked || !newGroupName.trim()" @click="addGroup">Add</button>
    </SettingRow>
    <SettingRow v-for="r in groupRoomsList" :id="`room-group-${r.id}`" :key="`rg-${r.id}`" :label="r.label">
      <GlassSelect :model-value="groupOfRoom(r, arrangement)" :options="groupChoices" :aria-label="`Group of ${r.label}`" :disabled="locked" @update:model-value="(v) => moveRoom(r.id, v)" />
      <SettingSwitch :model-value="isHidden(r.id)" label="Hide from my sky" :disabled="locked" @update:model-value="(on) => hideFromSky(r.id, on)" />
    </SettingRow>
    <SettingRow v-if="arranged" id="groups-reset" label="Back to Castle's groups" description="Companion, Work, Create, Connect and System, as built.">
      <button :disabled="locked" @click="saveGroups(EMPTY_GROUPS)">Put back</button>
    </SettingRow>
  </SettingGroup>

  <SettingGroup v-if="props.part === 'look'" id="top-bar" title="Top bar" note="HOME and APPS always show. Pinned rooms sit beside them; every other room opens from APPS.">
    <SettingRow v-for="r in pinnable" :id="`pin-${r.id}`" :key="r.id" :label="r.label">
      <!-- BROWSER's own settings fold out under its row, pinned or not (the pick rooms-accordion-1) -->
      <button v-if="r.id === 'browser'" class="chevron" :class="{ open: browserPanel }" :aria-expanded="browserPanel" aria-controls="browser" :title="browserPanel ? 'Hide the browser\'s settings' : 'Show the browser\'s settings'" @click="browserPanel = !browserPanel">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
      </button>
      <SettingSwitch :model-value="pinnedNow.includes(r.id)" :label="`Pin ${r.label} to the top bar`" :disabled="locked" @update:model-value="(on) => setPin(r.id, on)" />
      <template v-if="r.id === 'browser' && browserPanel" #below>
        <div id="browser" class="browser-panel" role="group" aria-label="The browser's settings">
        <SettingRow id="browser-opens" label="Browser opens" description="Its own window sits beside Castle on the right half of your screen; Inside Castle makes BROWSER a room of Castle's own window.">
          <SettingChoice :model-value="valueOf(settings, 'browserOpens')" :options="[{ value: 'window', label: 'Its own window' }, { value: 'castle', label: 'Inside Castle' }]" label="Browser opens" :disabled="locked" @update:model-value="(v) => saveRow('browser-opens', { browserOpens: v }).then(() => browserCloseAll()).catch(() => {})" />
        </SettingRow>
        <SettingRow id="browser-remember" label="Remember sign-ins" description="Stay signed in to sites (claude.ai for Artifacts, for one) in the browser window only. Applies to pages opened after the change.">
          <SettingSwitch :model-value="valueOf(settings, 'browserRemember')" label="Remember sign-ins" :disabled="locked" @update:model-value="(on) => saveRow('browser-remember', { browserRemember: on })" />
        </SettingRow>
        <SettingRow id="browser-block-ads" label="Block ads" :description="adsLine(ads, valueOf(settings, 'browserBlockAds'))">
          <SettingConfirm v-if="ads?.learned?.length || ads?.watched" label="Forget" sure="Forget what Castle learned" :disabled="locked" @confirm="forgetAds" />
          <SettingSwitch :model-value="valueOf(settings, 'browserBlockAds')" label="Block ads" :disabled="locked" @update:model-value="(on) => saveRow('browser-block-ads', { browserBlockAds: on }).then(readAds).catch(() => {})" />
          <template v-if="valueOf(settings, 'browserBlockAds') && ads?.learned?.length" #below>
            <p class="ads-learned">{{ learnedLine(ads.learned) }}</p>
          </template>
        </SettingRow>
        <SettingRow id="browser-silence" label="Silence BROWSER too" :disabled="isMac" :description="isMac ? 'A Mac lets no app silence a site. Use the site\'s own sound button.' : 'The speaker in the top bar also silences the sites open in BROWSER.'">
          <SettingSwitch :model-value="!isMac && valueOf(settings, 'soundSilencesBrowser')" label="Silence BROWSER too" :disabled="locked || isMac" @update:model-value="(on) => saveRow('browser-silence', { soundSilencesBrowser: on })" />
        </SettingRow>
        <SettingRow id="browser-ads-block" label="Always block" description="Sites Block ads always refuses on other sites' pages. One per line.">
          <template #below>
            <div class="ads-own">
              <textarea v-model="adsBlockDraft" rows="3" spellcheck="false" :disabled="locked" aria-label="Sites always blocked, one per line" placeholder="example.com" />
              <span v-if="adsBlockChanged" class="ads-own-actions">
                <button type="button" :disabled="locked" @click="saveRow('browser-ads-block', { browserAdsBlock: ownLines(adsBlockDraft) }).catch(() => {})">Save</button>
                <button type="button" @click="adsBlockDraft = ownText(valueOf(settings, 'browserAdsBlock'))">Put back</button>
              </span>
            </div>
          </template>
        </SettingRow>
        <SettingRow id="browser-ads-allow" label="Always allow" description="Sites Block ads never refuses, when a page you need stops working. One per line.">
          <template #below>
            <div class="ads-own">
              <textarea v-model="adsAllowDraft" rows="3" spellcheck="false" :disabled="locked" aria-label="Sites always allowed, one per line" placeholder="example.com" />
              <span v-if="adsAllowChanged" class="ads-own-actions">
                <button type="button" :disabled="locked" @click="saveRow('browser-ads-allow', { browserAdsAllow: ownLines(adsAllowDraft) }).catch(() => {})">Save</button>
                <button type="button" @click="adsAllowDraft = ownText(valueOf(settings, 'browserAdsAllow'))">Put back</button>
              </span>
            </div>
          </template>
        </SettingRow>
        <SettingRow id="browser-search-sites" label="Search sites" description="Your own, one per line: a name, then its search address with %s for the words." :tip="`Type the name and your words in the address bar, like: wiki rose garden. ${companionLabel} can give you a link to such a search when you ask.`">
          <template #below>
            <div class="ads-own">
              <textarea v-model="sitesDraft" rows="3" spellcheck="false" :disabled="locked" aria-label="Your search sites, one per line" placeholder="wiki https://en.wikipedia.org/w/index.php?search=%s" />
              <span v-if="sitesChanged" class="ads-own-actions">
                <button type="button" :disabled="locked || Boolean(siteWrong)" @click="saveRow('browser-search-sites', { browserSearchSites: ownLines(sitesDraft) }).catch(() => {})">Save</button>
                <button type="button" @click="sitesDraft = ownText(valueOf(settings, 'browserSearchSites'))">Put back</button>
                <small v-if="siteWrong" role="status">{{ siteWrong }}</small>
              </span>
            </div>
          </template>
        </SettingRow>
        <SettingRow id="browser-restore" label="Bring my tabs back when Castle opens" description="Your tabs come back after you close the browser, quit, or update, like Chrome. Private tabs never do, and nothing is kept while Remember sign-ins is off. Pages load when you open them.">
          <SettingSwitch :model-value="valueOf(settings, 'browserRestore')" label="Bring my tabs back when Castle opens" :disabled="locked" @update:model-value="(on) => saveRow('browser-restore', { browserRestore: on })" />
        </SettingRow>
        <SettingRow id="browser-profile-read" label="MY PROFILE reads your browsing" :description="`Each month's profile reading also looks at the sites you visited and what you searched for in Castle's browser, from your own memory database on this PC. ${companionLabel} never quotes an address or a search, it shapes only your reading, and nothing leaves your computer.`">
          <SettingSwitch :model-value="valueOf(settings, 'browserProfileRead')" label="MY PROFILE reads your browsing" :disabled="locked" @update:model-value="(on) => saveRow('browser-profile-read', { browserProfileRead: on })" />
        </SettingRow>
        <SettingRow id="browser-private-remember" :label="`Private browsing: remember for ${companionLabel}`" :description="`Adds private browsing too: when Remember sign-ins is off, the sites you open are kept in your own memory database on this PC for 30 days, never shown in any history. Only ${companionLabel} reads them, for your profile reading, never for its own traits.`">
          <SettingSwitch :model-value="valueOf(settings, 'browserPrivateRemember')" :label="`Private browsing: remember for ${companionLabel}`" :disabled="locked" @update:model-value="(on) => saveRow('browser-private-remember', { browserPrivateRemember: on })" />
        </SettingRow>
        <SettingRow id="link-open" label="Open links from chats" description="HOME chat, DEV chats and the CHAT room. Right-click a link to choose once.">
          <SettingChoice :model-value="valueOf(settings, 'linkOpen')" :options="[{ value: 'castle', label: 'Castle\'s browser' }, { value: 'system', label: 'Your browser' }, { value: 'ask', label: 'Ask each time' }]" label="Open links from chats" :disabled="locked" @update:model-value="(v) => saveRow('link-open', { linkOpen: v })" />
        </SettingRow>
        <SettingRow id="browser-new-tab" label="New tab shows" description="What a new tab opens on.">
          <SettingChoice :model-value="valueOf(settings, 'browserNewTab')" :options="[{ value: 'shortcuts', label: 'Shortcuts' }, { value: 'artifacts', label: 'Artifacts' }, { value: 'blank', label: 'Blank' }]" label="New tab shows" :disabled="locked" @update:model-value="(v) => saveRow('browser-new-tab', { browserNewTab: v })" />
        </SettingRow>
        <SettingRow id="downloads-folder" label="Download folder" :description="settings.downloadsFolder || 'Your Downloads folder'">
          <button :disabled="locked" @click="changeDownloadsFolder">Change</button>
        </SettingRow>
        <SettingRow id="downloads-sort" label="Sort by type" description="Each download goes into a folder for its type: Video, Music, Documents, Programs.">
          <SettingSwitch :model-value="valueOf(settings, 'downloadsSort')" label="Sort by type" :disabled="locked" @update:model-value="(on) => saveRow('downloads-sort', { downloadsSort: on })" />
        </SettingRow>
        <SettingRow id="browser-vault" label="Saved passwords" :description="vault.length ? `Sealed on this PC; ${companionLabel} never sees them. Fill puts one into its own site's sign-in page.` : 'None yet. Bring them from Chrome in the browser\'s welcome.'">
          <SettingConfirm v-if="vault.length" label="Remove all…" :disabled="locked" @confirm="rows.run('browser-vault', async () => { await vaultForget(null); vault = await vaultList() }).catch(() => {})" />
        </SettingRow>
        <ul v-if="vault.length" class="vault-list">
          <li v-for="login in vault" :key="login.id">
            <span>{{ login.host }}</span><span class="user">{{ login.username || '(no username)' }}</span>
            <button :disabled="locked" @click="rows.run('browser-vault', async () => { await vaultForget(login.id); vault = await vaultList() }).catch(() => {})">Remove</button>
          </li>
        </ul>
        <SettingRow id="browser-welcome" label="Bring things from Chrome" description="Opens the browser's welcome again: your history, bookmarks and saved passwords from Chrome, and the site check - each step your own yes or skip.">
          <button :disabled="locked" @click="rows.run('browser-welcome', () => browserWelcomeReopen()).catch(() => {})">Open the welcome</button>
        </SettingRow>
        <SettingRow id="browser-clear" label="Clear browsing data" description="Signs you out of every site in the browser window and clears its history. Castle's memory is not touched. Works while the browser window has a page open.">
          <SettingConfirm label="Clear…" :disabled="locked" @confirm="rows.run('browser-clear', () => browserClear()).catch(() => {})" />
        </SettingRow>
        </div>
      </template>
    </SettingRow>
    <SettingRow id="pins-reset" label="First pins" description="CHAT, PROJECTS and DEV.">
      <button :disabled="locked" @click="saveRow('pins-reset', { pinnedRooms: [...DEFAULT_PINS] })">Put back</button>
    </SettingRow>
  </SettingGroup>


  <SettingGroup v-if="props.part === 'look'" id="look" title="Look and tabs">
    <SettingRow id="theme" label="Theme" description="The look is chosen in the THEME room.">
      <button @click="emit('open-room', 'theme')">Open THEME</button>
    </SettingRow>
    <SettingRow id="wallpaper" label="Moving wallpapers" description="Some themes come alive on HOME." tip="On to begin with: The Star Shore's surf rolls, The Sunset Shore's waves wash in and The Emerald River flows, and The Constellation's stars twinkle. Turn it off if HOME feels slow: the still picture shows and nothing moves or loads. It rests when HOME or Castle is hidden, and stays still if your system asks for reduced motion.">
      <SettingSwitch :model-value="valueOf(settings, 'livingWallpaper')" label="Moving wallpapers" :disabled="locked" @update:model-value="(on) => saveRow('wallpaper', { livingWallpaper: on })" />
    </SettingRow>
    <SettingRow id="wallpaper-sound" label="Wallpaper sounds" description="The shores and the river play quietly on HOME." tip="On to begin with: the shores' waves and the river's water and birds play quietly on HOME, under any music, at the music slider's level. Turn it off for silence. It plays only while HOME is showing.">
      <SettingSwitch :model-value="valueOf(settings, 'wallpaperSound')" label="Wallpaper sounds" :disabled="locked" @update:model-value="(on) => saveRow('wallpaper-sound', { wallpaperSound: on })" />
    </SettingRow>
    <SettingRow id="diary-look" label="Diary" description="How DIARY is read. The pages stay the same." tip="The THEME room shows each one with the page it wears.">
      <SettingChoice :model-value="lookOf(settings.diaryLook)" :options="DIARY_LOOKS.map((l) => ({ value: l.id, label: l.label, title: l.line }))" label="Diary" :disabled="locked" @update:model-value="(id) => saveRow('diary-look', { diaryLook: id })" />
    </SettingRow>
    <SettingRow id="profile-look" label="Profile" :description="`How HOME's PROFILE tab shows the traits.`">
      <SettingChoice :model-value="profileLookOf(settings.profileLook)" :options="PROFILE_LOOKS.map((l) => ({ value: l.id, label: l.label, title: l.line }))" label="Profile" :disabled="locked" @update:model-value="(id) => saveRow('profile-look', { profileLook: id })" />
    </SettingRow>
    <SettingRow id="tab-order" label="Tab order" :description="settings.tabOrder?.length ? `Your own order. Drag a tab, or press ${words.moveKeys} on it.` : `The first order. Drag a tab, or press ${words.moveKeys} on it.`">
      <button :disabled="locked || !settings.tabOrder?.length" @click="saveRow('tab-order', { tabOrder: [] })">Put back</button>
    </SettingRow>
  </SettingGroup>

  <SettingGroup v-if="props.part === 'link'" id="link" title="Neural Link" tip="Your terminals leave each other notes in the memory folder's link folder. Nothing in the link folder leaves this computer.">
    <SettingRow id="link-on" label="Neural Link" description="Your terminals leave each other notes.">
      <SettingSwitch :model-value="valueOf(settings, 'linkOn')" label="Neural Link" :disabled="locked" @update:model-value="(on) => switchLink('link-on', { linkOn: on })" />
    </SettingRow>
    <SettingRow
      id="room-may-pass"
      label="Pass my words from the room"
      :disabled="settings.linkOn === false"
      :description="settings.linkOn === false ? 'Needs the Neural Link on.' : `Only your own lines, never a guest's, to your workspace.`"
      tip="Only lines you post yourself can be passed on - never a guest's. Your workspace answers in a note, and your companion says it in the room in its own words."
    >
      <SettingSwitch :model-value="valueOf(settings, 'roomMayPass')" label="Pass my words from the room" :disabled="locked || settings.linkOn === false" @update:model-value="(on) => switchLink('room-may-pass', { roomMayPass: on })" />
    </SettingRow>
    <SettingRow id="link-here" label="Terminals here" :disabled="!link?.on" :description="!link?.on ? 'Needs the Neural Link on.' : `${link.here.length} here, ${link.notes.length} ${link.notes.length === 1 ? 'note' : 'notes'} waiting.`">
      <button :disabled="!link?.on" @click="readLink">Look again</button>
      <template v-if="link?.on && (link.here.length || link.notes.length)" #below>
        <ul class="link-list">
          <li v-for="h in link.here" :key="h.terminal"><strong>{{ h.terminal }}</strong><span v-if="h.place"> - {{ h.place }}</span> (seen {{ h.seen }})</li>
          <li v-for="(n, i) in link.notes" :key="i">{{ n.from }} &rarr; {{ n.to }}: {{ n.about }}<span v-if="!n.wake"> (no knock)</span></li>
        </ul>
      </template>
    </SettingRow>
  </SettingGroup>
</template>

<style scoped src="./settings-page.css"></style>
<style scoped>
/* BROWSER's fold-out panel, to the pick rooms-accordion-1: an indented panel with an accent edge */
.chevron {
  display: inline-grid;
  place-items: center;
  width: 26px;
  height: 26px;
  margin-right: 8px;
  padding: 0;
  border: 0;
  border-radius: 50%;
  background: transparent;
  color: inherit;
  cursor: pointer;
  transition: transform 0.15s;
}
.group-name {
  width: 150px;
  margin-right: 8px;
  padding: 5px 8px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.2);
  color: var(--text);
  font: inherit;
  font-size: 13px;
}
.pack-ask {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
}
.pack-note {
  margin: 6px 0 0;
  font-size: 13px;
  color: var(--text-dim);
}
.chevron:hover {
  background: rgba(255, 255, 255, 0.08);
}
.chevron.open {
  transform: rotate(180deg);
}
.browser-panel {
  margin: 4px 0 6px;
  padding: 4px 0 4px 14px;
  border-left: 3px solid var(--accent);
  border-radius: 4px;
  background: rgba(255, 255, 255, 0.04);
}
</style>
<style scoped>
/* Block ads: what Castle learned, and the member's two lists */
.ads-learned {
  margin: 4px 0 0;
  font-size: 12.5px;
  color: var(--text-dim);
  overflow-wrap: anywhere;
}
.ads-own {
  display: grid;
  gap: 6px;
  max-width: 480px;
  margin-top: 4px;
}
.ads-own textarea {
  padding: 8px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.25);
  color: var(--text);
  font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
  font-size: 12.5px;
  resize: vertical;
}
.ads-own-actions {
  display: flex;
  gap: 8px;
}
</style>
