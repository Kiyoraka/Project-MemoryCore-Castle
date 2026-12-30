<script setup>
import { computed, defineAsyncComponent, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { listen } from '@tauri-apps/api/event'
import TopBar from './components/TopBar.vue'
import TerminalPanel from './components/TerminalPanel.vue'
import LinkMenu from './components/LinkMenu.vue'
import ClockWidget from './components/widgets/ClockWidget.vue'
import GaugeWidget from './components/widgets/GaugeWidget.vue'
import WeatherWidget from './components/widgets/WeatherWidget.vue'
import SolatWidget from './components/widgets/SolatWidget.vue'
import PetWidget from './components/widgets/PetWidget.vue'
import MusicWidget from './components/music/MusicWidget.vue'
import DisksWidget from './components/widgets/DisksWidget.vue'
import SentinelWidget from './components/widgets/SentinelWidget.vue'
import SweepWidget from './components/widgets/SweepWidget.vue'
import SweepSheetHost from './components/widgets/SweepSheetHost.vue'
import AutomationsWidget from './components/widgets/AutomationsWidget.vue'
import CalendarWidget from './components/widgets/CalendarWidget.vue'
import DreamsWidget from './components/widgets/DreamsWidget.vue'
import DreamsHost from './components/dream/DreamsHost.vue'
import { useDreams } from './components/dream/useDreams.js'
import SetupView from './views/SetupView.vue'
import HomeCards from './components/widgets/HomeCards.vue'
import UsageWidget from './components/widgets/UsageWidget.vue'
import CreditWidget from './components/widgets/CreditWidget.vue'
import DatabaseOffer from './components/DatabaseOffer.vue'
import { shouldOffer } from './components/database.js'
import { startHeartbeat } from './components/heartbeat.js'
import CompanionHeader from './components/CompanionHeader.vue'
import { packsList, packsShelf, packInstallShelf, alertActiveRoom, browserOpen, nodePrepare, onBrowserPutInChat, onBrowserShowRoom, onBrowserUnread, onNodeInstall, onOpenChat, onOpenRoom, onProviderChanged } from './api/castle.js'
import { prepareStudio } from './composables/useStudio.js'
import { prepareLibrary } from './composables/useLibrary.js'
import { loadUserThemes } from './composables/useThemes.js'
import { prepareAppearance } from './composables/useAppearance.js'
import { prepareWorld } from './composables/useWorld.js'
import { loaderBegin, loaderDone, loaderEnd, loaderExpect, loaderRemember } from './loader/loader.js'
import ModalSheet from './components/ModalSheet.vue'
import EditionGate from './components/EditionGate.vue'
// a special edition's COMPANY room: present only when its private overlay is copied in for its build
const CompanyRoom = Object.values(import.meta.glob('./company/CompanyRoom.vue', { eager: true, import: 'default' }))[0] ?? null
// and its HOME card: the person's company at a glance, by their role
const CompanyCard = Object.values(import.meta.glob('./company/CompanyCard.vue', { eager: true, import: 'default' }))[0] ?? null
import { canResearch, edition, loadEdition } from './components/edition.js'
import { setGaugeLook } from './components/widgets/gaugelook.js'
import { report as reportProblem, setPlace } from './components/problems.js'
import BackupPanel from './components/BackupPanel.vue'
import SentinelSheet from './components/SentinelSheet.vue'
import AppsView from './views/AppsView.vue'
import MyProfileView from './views/myprofile/MyProfileView.vue'
import MemoryRoom from './views/MemoryRoom.vue'
import LibraryView from './views/LibraryView.vue'
import MarketView from './views/MarketView.vue'
import MessagingView from './views/MessagingView.vue'
import AutomationsView from './views/AutomationsView.vue'
import CalendarView from './views/CalendarView.vue'
import CommandView from './views/CommandView.vue'
import FinanceView from './views/FinanceView.vue'
import LauncherView from './views/LauncherView.vue'
import PackRoom from './packs/PackRoom.vue'
import HomeOrbs from './packs/HomeOrbs.vue'
import StandDials from './components/widgets/StandDials.vue'
import { isPackRoom, packIdOf, packTabsOf, packsToFetch } from './packs/packrooms.js'
import { DEFAULT_PINS, badgesFor, barPins, cleanPins, headerTabs, opensLauncher, setPinned, windowRoom } from './launcher.js'
import { calendarCard, prepareCalendar, refreshCalendarCard } from './composables/useCalendar.js'
import { automations, prepareAutomations } from './composables/useAutomations.js'
import ThemeView from './views/ThemeView.vue'
import StudioView from './views/StudioView.vue'
import AppearanceView from './views/AppearanceView.vue'
import StoryView from './views/StoryView.vue'
import WorldsmithView from './views/WorldsmithView.vue'
import ScriptoriumView from './views/ScriptoriumView.vue'
import PhotoView from './views/PhotoView.vue'
import MusicStudioView from './views/MusicStudioView.vue'
import WorldView from './views/WorldView.vue'
import ChatRoomView from './views/ChatRoomView.vue'
import BrowserWindow from './browser/BrowserWindow.vue'
import DevView from './views/DevView.vue'
import RoomOutCard from './rooms/RoomOutCard.vue'
import { moveButton, outAfter } from './rooms/roomwindow.js'
import { letGo, paint } from './composables/usePaint.js'
import { onRoomWindow, roomWindowClose, roomWindowOpen, roomWindows, roomWindowsRestore } from './api/castle.js'
import SettingsView from './views/SettingsView.vue'
import UpdateChip from './components/UpdateChip.vue'
import { valueOf } from './components/settings/settingsDefaults.js'
import QuotaGlow from './components/QuotaGlow.vue'
import UsageReveal from './components/UsageReveal.vue'
import ThemeMotion from './components/ThemeMotion.vue'
import ThemeVideo from './components/ThemeVideo.vue'
import ThemeSound from './components/ThemeSound.vue'
import ThemeScene from './components/ThemeScene.vue'
import { scenePlace } from './themes/scenes.js'
import WhatsNew from './components/WhatsNew.vue'
// the guide's words and pictures load only when it is opened
const GuideSheet = defineAsyncComponent(() => import('./components/guide/GuideSheet.vue'))
import { sectionFor, unseenSections } from './components/changelog.js'
import { moveTab, orderTabs } from './components/taborder.js'
import { WIDGETS, closeButton, dragBegins, isOn, memberPlace, resetPatch, scaleOf, startsOnControl, switchPatch, hasItsDatabase, hasItsKey, roomIsOn, restsIn } from './components/widgets/widgetplaces.js'
import { boxOf, cellsOf, chosenSize, columnsFor, completeGrid, gapWheel, geometry, gridPatch, layoutFor, moveTo, resizeTo, sizeChoices, snapOf, snapPatch, tidy, COLS } from './components/widgets/widgetgrid.js'
import { isCreditWidget } from './components/widgets/credits.js'
import changelog from '../CHANGELOG.md?raw'
import { version as appVersion } from '../package.json'
import NoticeToasts from './components/NoticeToasts.vue'
import MeterAlert from './components/MeterAlert.vue'
import ReportHost from './components/reports/ReportHost.vue'
import AmbientMusic from './components/AmbientMusic.vue'
import { entitlementNow, avatarGet, backupNow, backupStatus, dbMemory, dbPlace, dbStart, dbStatus, getSettings, onAutomations, onCalendar, hideCastle, telegramBridgeStatus, discordBridgeStatus, whatsappBridgeStatus, keyStatus, memoryHome, saveSettings, onBackupDone, onStoryOutput, versionSeen } from './api/castle.js'
import { DEFAULT_THEME_ID, applyTheme, builtInThemes, chooseTheme, fromUserFolders, placeStyle, skinClass } from './themes/loader.js'

// The rooms across the top. A room whose MemoryCore feature is not installed stays hidden
// (`needs`); the rest always show.
const allTabs = [
  { id: 'home', label: 'HOME' },
  // a special edition's COMPANY room comes right after HOME (only when its overlay is built in)
  ...(CompanyRoom ? [{ id: 'company', label: 'COMPANY' }] : []),
  { id: 'theme', label: 'THEME' },
  // Kiyo's room of Start-menu apps. Its id stays `apps` (saved tab order, room switches and the code all use it);
  // only the label is DESKTOP, so the name APPS can belong to the room launcher (id `launcher`) that comes next.
  { id: 'apps', label: 'DESKTOP' },
  { id: 'myprofile', label: 'MY PROFILE' },
  { id: 'diary', label: 'DIARY', needs: 'diary' },
  { id: 'projects', label: 'PROJECTS', needs: 'projects' },
  { id: 'library', label: 'LIBRARY' },
  { id: 'appearance', label: 'APPEARANCE' },
  { id: 'studio', label: 'STUDIO' },
  { id: 'photo', label: 'PHOTO' },
  { id: 'music', label: 'MUSIC STUDIO' },
  { id: 'story', label: 'STORY' },
  { id: 'world', label: 'WORLD' },
  { id: 'chat', label: 'CHAT' },
  { id: 'dev', label: 'DEV' },
  { id: 'command', label: 'COMMAND' },
  { id: 'market', label: 'MARKET' },
  { id: 'messaging', label: 'MESSAGING' },
  { id: 'automations', label: 'AUTOMATIONS' },
  { id: 'calendar', label: 'CALENDAR' },
  { id: 'worldsmith', label: 'WORLDSMITH' },
  { id: 'scriptorium', label: 'SCRIPTORIUM' },
  { id: 'finance', label: 'FINANCE' },
  // tiles that open the BROWSER window instead of a room (launcher.js windowRoom)
  { id: 'browser', label: 'BROWSER' },
  { id: 'artifacts', label: 'ARTIFACTS' },
]
// dev only: ?tab=<room> opens a room straight away (for checking a room in a browser)
const devTab = import.meta.env.DEV ? new URLSearchParams(location.search).get('tab') : null
const active = ref(devTab || 'home')
// HOME's chat panel: the BROWSER window's Put in chat writes a page's address into its box
const homePanel = ref(null)
// HOME's widget grid: a wheel turned between its cards lands on HOME (the grid lets those presses
// through), so HOME hands it on (#123). A wheel over a card or the chat panel is theirs.
const gridEl = ref(null)
function onHomeWheel(event) {
  const grid = gridEl.value
  if (!grid || grid.contains(event.target) || homePanel.value?.$el?.contains?.(event.target)) return
  const dy = gapWheel(event, grid.getBoundingClientRect())
  if (dy) grid.scrollTop += dy
}
// BROWSER and ARTIFACTS (from APPS or a pinned tab) open the browser window; Castle stays where it was
// Settings > Rooms > BROWSER > Browser opens: its own window, or a room inside Castle
const browserOpens = ref('window')
watch(active, (id, before) => {
  const opens = windowRoom(id, browserOpens.value)
  if (!opens) return
  active.value = before && !windowRoom(before) ? before : 'home'
  browserOpen(opens.url).catch(() => {})
})
// What HOME shows (memory_home), the backup card, the portrait and the CLI chip.
const home = ref(null)
let stopAutomations
let stopCalendar
const backup = ref(null)
// the DATABASE card: { engine, memory }
const database = ref(null)
// the one-time offer after an update (memory still in files, no database yet)
const databaseOffer = ref(false)
const databaseBytes = ref(0)
const databaseSource = ref('download')
const offerFacts = ref({ offerSeen: true, hadCastleBefore: false, hasFolder: false })
const avatar = ref(null)
const memoryFolder = ref('')
const backupOpen = ref(false)
// the Sentinel, opened from its shield on the top bar
const sentinelOpen = ref(false)
// the Settings sheet and the section it opens on
const settingsOpen = ref(false)
const settingsSection = ref('companion')
// the update line for Settings > About
const updateInfo = ref(null)
// Settings > About > Update by itself (UpdateChip reads what is busy from busy.js itself)
const updateByItself = ref(false)
// the Dreams page (HOME's card and Settings open it). Settings steps aside for it and comes back after,
// because two sheets at once would both answer Esc and Tab.
const dreams = useDreams()
watch(dreams.page, (from, was) => {
  if (from === 'settings') settingsOpen.value = false
  else if (was === 'settings') openSettings('database#memory-carry')
})
// Rooms that are built; any other room shows its name until its phase lands.
const BUILT = new Set(['browser', 'launcher', 'home', 'theme', 'apps', 'myprofile', 'diary', 'projects', 'library', 'studio', 'appearance', 'story', 'world', 'chat', 'dev', 'market', 'messaging', 'automations', 'calendar', 'finance', 'worldsmith', 'scriptorium', 'photo', 'music', 'command', ...(CompanyRoom ? ['company'] : [])])
// Tabs with something new waiting (the story speaking while the member is elsewhere).
const marks = ref([])
const memberName = ref('')
const storyOpened = ref(active.value === 'story')
// WORLDSMITH stays mounted once opened, so a frozen value keeps holding while the member plays
const worldsmithOpened = ref(active.value === 'worldsmith')
// SCRIPTORIUM stays mounted once opened, so the open documents and their undo stay while the member is elsewhere
const scriptoriumOpened = ref(active.value === 'scriptorium')
// PHOTO stays mounted once opened, so the picture, its layers and its undo pills wait while the member is elsewhere
const photoOpened = ref(active.value === 'photo')
// MUSIC STUDIO stays mounted once opened, so the open song, its mix and its undo wait while the member is elsewhere
const musicOpened = ref(active.value === 'music')
// STUDIO stays mounted once opened, so a painting in PAINT and its undo wait while the member is elsewhere
const studioOpened = ref(active.value === 'studio')
// Settings > Rooms > SCRIPTORIUM's Layout: 'classic' or 'studio'
const scriptoriumLayout = ref('classic')
const chatOpened = ref(active.value === 'chat')
// DEV stays mounted once opened, so its project sessions keep going behind the other rooms
const devOpened = ref(active.value === 'dev')
// BROWSER inside Castle stays mounted once opened, so its pages keep going behind the other rooms
const browserOpened = ref(false)
// where APPS was opened from, so Esc there goes back
const previousRoom = ref('home')
const launcherView = ref(null)
const launcherSearch = ref(false)
// a page problem names the room it happened in (problems.js)
watch(active, (room) => setPlace(room), { immediate: true })
watch(active, (room, was) => {
  if (room !== 'launcher') launcherSearch.value = false
  if (room === 'launcher' && was && was !== 'launcher') previousRoom.value = was
  if (room === 'launcher') refreshPending()
  alertActiveRoom(room).catch(() => {})
  if (room !== 'home') arranging.value = false
  if (room === 'story') storyOpened.value = true
  if (room === 'worldsmith') worldsmithOpened.value = true
  if (room === 'scriptorium') scriptoriumOpened.value = true
  if (room === 'photo') photoOpened.value = true
  if (room === 'music') musicOpened.value = true
  if (room === 'studio') studioOpened.value = true
  if (room === 'chat') chatOpened.value = true
  if (room === 'dev') devOpened.value = true
  if (room === 'browser') browserOpened.value = true
})
// a file a HOME card asked to open in its room
const roomFile = ref('')
const memoryStamp = ref(0)
// rooms the member switched off in Settings are not available (never removed)
const rooms = ref({})
// The top bar shows a room even while it is switched off, so its page may open (and be refused) before
// the switch: a room switched on starts its kept-alive page afresh, which prepares its session again.
const roomKeys = ref({})
watch(rooms, (now, before) => {
  for (const id of Object.keys(now ?? {})) {
    if (now[id] !== false && (before ?? {})[id] === false) roomKeys.value = { ...roomKeys.value, [id]: (roomKeys.value[id] ?? 0) + 1 }
  }
})
const barClock = ref({ enabled: false, format: '24h' })
const usageCard = ref(true)
// HOME's widgets as the member arranged them (WIDGETS): on or off, size, and places per theme
const widgetPrefs = ref({})
const arranging = ref(false)
const drag = ref(null) // { id, x, y, dx, dy, box }
const homeEl = ref(null)
// the member's own tab order (dragged in the top bar); empty = Castle's order
const tabOrder = ref([])
// rooms that came as packs (the loader): installed packs, each a room of its own after the built-in ones
const packTabs = ref([])
// the installed packs as listed: a pack sealed by Kiyo may place orbs on HOME (HomeOrbs)
const packList = ref([])
async function loadPacks() {
  try {
    packList.value = await packsList()
    packTabs.value = packTabsOf(packList.value)
  } catch {
    packList.value = []
    packTabs.value = []
  }
}
// a client edition (edition.rs): its door, and the rooms its signed-in account may open (entitlement.rs)
// the public Castle too: the rooms this member's type opens (the Portfolio's E.154; `closed` lists the rest)
const gate = ref({ gate: false, open: true, rooms: null, problem: null, closed: [] })
async function readGate() {
  await loadEdition()
  try {
    gate.value = await entitlementNow()
  } catch {
    if (edition.value.gate) gate.value = { gate: true, open: false, rooms: null, problem: null, closed: [] }
  }
  fetchEditionPacks()
}
// an open edition fetches the packs its account holds from the shelf by itself, so their orbs are on HOME
// at sign-in (packrooms.js packsToFetch); a failure is kept as a problem and tried at the next read
let fetchingPacks = false
async function fetchEditionPacks() {
  if (fetchingPacks || !gate.value.gate || !gate.value.open) return
  fetchingPacks = true
  try {
    const wanted = packsToFetch(await packsShelf(), gate.value.rooms ?? [])
    for (const id of wanted) {
      try {
        await packInstallShelf(id)
      } catch (e) {
        reportProblem('pack', e, id)
      }
    }
    if (wanted.length) await loadPacks()
  } catch {
    // the shelf could not be read: the next read tries again
  } finally {
    fetchingPacks = false
  }
}
// in an edition a room shows only when the account holds it (HOME always); in the public Castle as the
// member set it, less the rooms their type does not open
function entitled(id) {
  if (!gate.value.gate) return rooms.value[id] !== false && !(gate.value.closed ?? []).includes(id)
  return id === 'home' || (gate.value.rooms ?? []).includes(id)
}
const tabs = computed(() =>
  // APPS shows every room the member has: a room they removed in Settings > Rooms is gone from here and
  // from the top bar until they add it back (rooms.rs). A room whose MemoryCore feature is missing stays out too.
  orderTabs([...allTabs, ...packTabs.value], tabOrder.value).filter((tab) => entitled(tab.id) && (!tab.needs || home.value?.features?.[tab.needs])),
)
// the room open now was just removed: back to HOME
watch(tabs, (list) => {
  if (active.value !== 'home' && active.value !== 'launcher' && BUILT.has(active.value) && !list.some((t) => t.id === active.value)) active.value = 'home'
})
// Chats waiting for the member's approval (Telegram, Discord, WhatsApp): the badge on MESSAGING.
const pendingChats = ref(0)
async function refreshPending() {
  if (rooms.value.messaging === false || !rooms.value.messaging) { pendingChats.value = 0; return }
  const got = await Promise.allSettled([telegramBridgeStatus(), discordBridgeStatus(), whatsappBridgeStatus()])
  pendingChats.value = got.filter((g) => g.status === 'fulfilled' && g.value?.pending).length
}
// The news in the browser window's tabs (browser.rs reads each site's own title): its count on the
// BROWSER tile and tab, and the glow when it rises while the browser window is not in front.
const browserUnread = ref({ count: 0, title: '' })
function heardBrowserUnread(next) {
  const rose = next.count > browserUnread.value.count
  browserUnread.value = { count: next.count, title: next.title }
  // inside Castle "away" is BROWSER not being the room in front
  const away = browserOpens.value === 'castle' ? active.value !== 'browser' : next.away
  if (next.count === 0) marks.value = marks.value.filter((m) => m !== 'browser')
  else if (rose && away && !marks.value.includes('browser')) marks.value = [...marks.value, 'browser']
}
// What each tile in APPS says is waiting: only state Castle already holds, nothing is fetched for it.
const badges = computed(() => badgesFor({
  automations: rooms.value.automations ? automations.value : null,
  pending: pendingChats.value,
  marks: marks.value,
  calendar: rooms.value.calendar ? calendarCard.value : null,
  browser: browserUnread.value,
}))
// HOME's DEV chips (devchips.js): a click opens DEV on that tab, and the "needs your go" and
// "finished" chips not seen yet are counted on the DEV button until that tab is opened.
const devWanted = ref(null) // { slot, folder, stamp }
const devChips = ref([]) // [{ key, slot }] said since Castle started
const devSeen = ref(new Set())
const devSlot = ref(null) // the tab DEV shows
const devUnseen = computed(() => devChips.value.filter((chip) => !devSeen.value.has(chip.key)).length)
function seeDevTab() {
  if (active.value !== 'dev' || devSlot.value === null) return
  const now = devChips.value.filter((chip) => chip.slot === devSlot.value && !devSeen.value.has(chip.key))
  if (now.length) devSeen.value = new Set([...devSeen.value, ...now.map((chip) => chip.key)])
}
watch([active, devSlot, devChips], seeDevTab)
const heardDevChips = (event) => (devChips.value = Array.isArray(event.detail) ? event.detail : [])
function openDevTab(event) {
  const { slot = null, folder = null } = event.detail ?? {}
  if (!tabs.value.some((t) => t.id === 'dev')) return
  devWanted.value = { slot, folder, stamp: Date.now() }
  active.value = 'dev'
}
// The rooms pinned to the top bar (Settings `pinnedRooms`); every other room opens from APPS, the room launcher.
const pins = ref([...DEFAULT_PINS])
// the member's own groups for APPS (Settings roomGroups); null: Castle's five
const roomGroups = ref(null)
// What the top bar holds: HOME, APPS, the pinned rooms, and the open room if it is not pinned.
// a client edition pins its own rooms until the member pins one of them (launcher.js barPins)
const barTabs = computed(() => headerTabs(tabs.value, barPins(pins.value, tabs.value, gate.value.gate), active.value))
// A room that is not in the bar can still have something new (the story speaking): APPS says so.
const barMarks = computed(() => {
  const shown = new Set(barTabs.value.map((t) => t.id))
  return marks.value.some((m) => !shown.has(m)) ? [...marks.value, 'launcher'] : marks.value
})
// a room switched off closes: its tab goes, its mark clears, a kept-alive room unmounts
watch(tabs, (list) => {
  const ids = new Set(list.map((t) => t.id))
  if (!ids.has(active.value) && active.value !== 'launcher') active.value = 'home'
  if (!ids.has('story')) storyOpened.value = false
  if (!ids.has('worldsmith')) worldsmithOpened.value = false
  if (!ids.has('scriptorium')) scriptoriumOpened.value = false
  if (!ids.has('photo')) photoOpened.value = false
  if (!ids.has('music')) musicOpened.value = false
  if (!ids.has('studio')) studioOpened.value = false
  if (!ids.has('chat')) chatOpened.value = false
  if (!ids.has('dev')) devOpened.value = false
  marks.value = marks.value.filter((m) => ids.has(m))
})
const companion = ref('Your companion')
const cli = ref('claude')
const settingsStamp = ref(0)
// The first-run setup: open until it is done; reopened from the panel or the gear.
const setupOpen = ref(false)
const setupReopened = ref(false)
const theme = ref(null)
// the theme's meters: ring, speedometer or energy (gaugelook.js), read by every HOME meter
watch(theme, (t) => setGaugeLook(t), { immediate: true })
// Settings > Rooms > Moving wallpapers (livingWallpaper): a theme's looping video (ThemeVideo) or drawn
// motion (ThemeMotion), on unless the member turned it off; off, HOME shows the still picture
const wallpaperMotion = ref(false)
// Settings > Rooms > Wallpaper sounds (wallpaperSound): a theme's looping sound (ThemeSound), on unless turned off
const wallpaperSound = ref(false)
const themeNotice = ref('')
const activeLabel = computed(() => tabs.value.find((t) => t.id === active.value)?.label ?? '')
const widgets = computed(() => theme.value?.widgets ?? {})
// The keys saved in Settings > Keys: a credit widget shows only once its key is there.
const savedKeys = ref([])
// The widgets HOME draws: switched on, placed by the theme (all but the clock and the gauges),
// and for a credit widget, its key saved.
// clock, gauges, Sweep and weather show even when a theme names no place for them (Sweep and weather then take their own)
const SELF_PLACED = ['clock', 'gauges', 'sweep', 'weather', 'solat', 'pet', 'music', 'disks', 'sentinel', 'automations', 'calendar', 'company', 'notes', 'dreams']
// how many answers came in HOME's Chat since Castle started: the pet is glad of each
const homeReplies = ref(0)
const FALLBACK_PLACES = { sweep: { right: '31%', top: '22%' }, weather: { left: '2%', bottom: '4%' }, solat: { left: '30%', bottom: '4%' }, pet: { left: '30%', bottom: '34%' }, music: { right: '2%', top: '18%' }, disks: { right: '2%', bottom: '4%' }, sentinel: { right: '43%', top: '22%' }, automations: { right: '2%', top: '38%' }, calendar: { right: '2%', top: '62%' }, dreams: { right: '23%', top: '62%' } }
const shownWidgets = computed(() =>
  [...(CompanyCard ? ['company'] : []), ...WIDGETS.map((w) => w.id)].filter(
    (id) => !restsIn(theme.value, id) && isOn(id, { ...widgetPrefs.value, showUsageCard: usageCard.value }) && (SELF_PLACED.includes(id) || widgets.value[id] || memberPlace(widgetPrefs.value, theme.value?.id, id)) && hasItsKey(id, savedKeys.value) && roomIsOn(id, rooms.value) && hasItsDatabase(id, database.value?.memory?.movedIn),
  ),
)

// HOME's widgets on the grid (widgetgrid.js, W4): every widget keeps its cells, one arrangement for
// every theme. The grid fills HOME beside the chat panel and scrolls when the cards are taller.
const homeSize = ref({ width: 0, height: 0 })
const gridArea = ref({ left: 0, top: 0, width: 0, height: 0 })
function measureHome() {
  const el = homeEl.value
  if (!el) return
  const home = el.getBoundingClientRect()
  if (!home.width || !home.height) return // HOME is hidden behind another room
  const panel = homePanel.value?.$el?.getBoundingClientRect?.()
  // beside the chat panel; while the panel is widened over HOME, where it normally ends
  const panelEnd = panel && panel.width && panel.width < home.width * 0.6 ? panel.right - home.left : home.width * 0.326
  const left = Math.round(panelEnd + 16)
  const top = Math.round(home.height * 0.03)
  homeSize.value = { width: Math.round(home.width), height: Math.round(home.height) }
  // room at the bottom for Manage widgets and the arrange bar
  gridArea.value = { left, top, width: Math.max(0, Math.round(home.width * 0.98) - left), height: Math.max(0, Math.round(home.height) - top - 64) }
}
let homeWatch = null
const gridReady = computed(() => gridArea.value.width > 0 && !!theme.value)
const snapOn = computed(() => snapOf(widgetPrefs.value))
// snap on: 6, 4 or 2 columns from the width; snap off: always the six columns, squeezed if narrow
const gridCols = computed(() => (snapOn.value ? columnsFor(gridArea.value.width) : COLS))
const gridGeo = computed(() => geometry(gridArea.value.width, gridCols.value))
// a narrower HOME is worked out from the full layout and is not arranged by hand
const gridNarrow = computed(() => snapOn.value && gridCols.value < COLS)
function startsFrom(id) {
  return { old: memberPlace(widgetPrefs.value, theme.value?.id, id), size: widgetPrefs.value.widgetSizes?.[id], theme: widgets.value[id] ?? FALLBACK_PLACES[id] }
}
// every shown widget with its cells (a widget without any gets them here, and they are kept below)
const fullGrid = computed(() =>
  completeGrid(widgetPrefs.value.widgetGrid ?? {}, shownWidgets.value, startsFrom, gridReady.value ? { home: homeSize.value, area: gridArea.value } : null),
)
// the six-column cells of the shown widgets: packed with no overlap when snapping, free otherwise
const fullCells = computed(() => layoutFor(cellsOf(fullGrid.value, shownWidgets.value), { snap: snapOn.value, cols: COLS }))
const drawnCells = computed(() => layoutFor(drag.value?.cells ?? fullCells.value, { snap: snapOn.value, cols: gridCols.value }))
const cellOf = computed(() => Object.fromEntries(drawnCells.value.map((c) => [c.id, c])))
const gridRows = computed(() => drawnCells.value.reduce((m, c) => Math.max(m, c.y + c.h), 0))
const gridCanvasStyle = computed(() => ({
  width: `${gridGeo.value.width}px`,
  marginLeft: `${gridGeo.value.offset}px`,
  height: `${Math.max(0, (gridRows.value + (arranging.value ? 1 : 0)) * gridGeo.value.rowPitch - gridGeo.value.gap)}px`,
}))
// arrange mode, snap on: the empty cells show
const guideCells = computed(() => {
  if (!arranging.value || !snapOn.value) return []
  const out = []
  for (let y = 0; y < gridRows.value + 1; y++) for (let x = 0; x < gridCols.value; x++) out.push({ key: `${x}-${y}`, ...boxOf({ x, y, w: 1, h: 1 }, gridGeo.value) })
  return out
})
// the scrollbar stands in the margin beside the cards, never on them (the margin is 2% of HOME)
const gridBox = computed(() => ({ ...gridArea.value, width: gridArea.value.width + Math.min(12, Math.round(homeSize.value.width * 0.02)) }))
const px = (box) => ({ left: `${box.left}px`, top: `${box.top}px`, width: `${box.width}px`, height: `${box.height}px` })

function slotStyle(id) {
  // a theme's own scene may place the widget itself (themes/scenes.js); otherwise its grid cell
  const own = scenePlace(id, { theme: theme.value })
  if (own) return own
  const cell = cellOf.value[id]
  if (!cell) return { display: 'none' }
  // the theme's text size inside the card (its widgetScale); it never changes the cells taken
  return { ...px(boxOf(cell, gridGeo.value)), '--content-scale': scaleOf(id, {}, theme.value) }
}

// A widget that gets its first cells (first start, a new widget, an older Castle's corners) keeps
// them, so a theme change or a restart never moves it.
let gridTimer = null
watch(fullGrid, (grid) => {
  clearTimeout(gridTimer)
  if (!gridReady.value || grid === (widgetPrefs.value.widgetGrid ?? {})) return
  gridTimer = setTimeout(() => {
    if (!drag.value && gridReady.value && fullGrid.value === grid) saveWidgets({ widgetGrid: grid })
  }, 400)
})

async function saveWidgets(patch) {
  widgetPrefs.value = { ...widgetPrefs.value, ...patch }
  try {
    const { settings } = await getSettings()
    await saveSettings({ ...settings, ...patch })
  } catch {
    // outside Castle's window: the arrangement holds until the page reloads
  }
}

// The close button in a widget's corner switches it off right there, with the very patch WIDGETS'
// switch saves; WIDGETS brings it back. The theme picks the symbol (closeButton), its skin the look.
const closeLook = computed(() => closeButton(theme.value))
function widgetName(id) {
  return WIDGETS.find((w) => w.id === id)?.name ?? id
}
function powerDown(id) {
  // HOME reads Usage from its own switch (it also stops Castle asking the CLIs)
  if (id === 'usage') usageCard.value = false
  return saveWidgets(switchPatch(id, false, widgetPrefs.value))
}

// A widget moves (or, by its corner, resizes) by the pointer - in arrange mode at once, and on HOME
// itself once the pointer has moved a few pixels (a still press stays a click, and a press on a
// button, link or field never drags). Snap on, it goes by whole cells and the cards it meets move
// aside as it goes; snap off, it goes anywhere.
let pressed = null // { id, mode, x, y, pointerId, el } until the drag begins
function startDrag(event, id, mode = 'move') {
  if (event.button !== 0 || gridNarrow.value || !cellOf.value[id]) return
  const tags = event.composedPath().filter((n) => n instanceof Element && event.currentTarget.contains(n)).map((n) => n.tagName)
  if (!arranging.value && startsOnControl(tags)) return
  pressed = { id, mode, x: event.clientX, y: event.clientY, pointerId: event.pointerId, el: event.currentTarget }
  if (arranging.value || mode === 'resize') beginDrag()
}

function beginDrag() {
  pressed.el.setPointerCapture?.(pressed.pointerId)
  const start = fullCells.value.map((c) => ({ ...c }))
  drag.value = { id: pressed.id, mode: pressed.mode, x: pressed.x, y: pressed.y, moved: false, start, from: start.find((c) => c.id === pressed.id), cells: start }
}

function moveDrag(event) {
  if (pressed && !drag.value && dragBegins(event.clientX - pressed.x, event.clientY - pressed.y)) beginDrag()
  const d = drag.value
  if (!d) return
  const dx = (event.clientX - d.x) / gridGeo.value.colPitch
  const dy = (event.clientY - d.y) / gridGeo.value.rowPitch
  const snap = snapOn.value
  const cells = d.mode === 'resize' ? resizeTo(d.start, d.id, d.from.w + dx, d.from.h + dy, { snap }) : moveTo(d.start, d.id, d.from.x + dx, d.from.y + dy, { snap })
  drag.value = { ...d, moved: d.moved || event.clientX !== d.x || event.clientY !== d.y, cells }
}

async function endDrag() {
  pressed = null
  const d = drag.value
  if (!d) return
  drag.value = null
  if (!d.moved) return
  // the release after a drag is not a click on whatever card row it ended over
  const swallow = (e) => { e.stopPropagation(); e.preventDefault() }
  window.addEventListener('click', swallow, { capture: true, once: true })
  setTimeout(() => window.removeEventListener('click', swallow, { capture: true }), 0)
  await saveWidgets(gridPatch(fullGrid.value, d.cells))
}

// arrange mode: a size chip under a card, Tidy up, and the Snap to grid switch
function sizeWidget(id, w, h) {
  return saveWidgets(gridPatch(fullGrid.value, resizeTo(fullCells.value, id, w, h, { snap: snapOn.value })))
}
function tidyWidgets() {
  return saveWidgets(gridPatch(fullGrid.value, tidy(fullCells.value)))
}
function setSnap(on) {
  return saveWidgets(snapPatch(fullGrid.value, on).patch)
}
function resetWidgets() {
  return saveWidgets({ ...resetPatch(), widgetGrid: {} })
}

function arrange() {
  active.value = 'home'
  arranging.value = true
}

const onArrangeKey = (event) => event.key === 'Escape' && arranging.value && (arranging.value = false)

// "What's new" after an update: the sections since the version last seen, once. The very first
// launch only records the version. dev only: ?whatsnew=<version> shows that version's notes.
const whatsNew = ref(null)
// the room the guide was opened from, or null while it is closed; dev only: ?guide=<room>
const guide = ref(import.meta.env.DEV ? new URLSearchParams(location.search).get('guide') : null)
let whatsNewChecked = false
async function checkWhatsNew(lastSeen) {
  if (whatsNewChecked) return
  whatsNewChecked = true
  const devWhatsNew = import.meta.env.DEV ? new URLSearchParams(location.search).get('whatsnew') : null
  if (devWhatsNew) {
    const s = sectionFor(changelog, devWhatsNew)
    whatsNew.value = { version: devWhatsNew, sections: s ? [s] : [] }
    return
  }
  if (lastSeen === appVersion) return
  const sections = unseenSections(changelog, lastSeen, appVersion)
  try {
    await versionSeen(appVersion)
  } catch {
    return // outside Castle's window
  }
  if (sections.length) whatsNew.value = { version: appVersion, sections }
}

function showWhatsNew() {
  const s = sectionFor(changelog, appVersion)
  whatsNew.value = { version: appVersion, sections: s ? [s] : [] }
}

async function loadSettingsAndTheme() {
  let wanted = DEFAULT_THEME_ID
  let lastSeen = null
  loaderBegin('settings', 'Reading your settings', 'settings.json')
  try {
    const view = await getSettings()
    lastSeen = view.settings.lastSeenVersion ?? null
    offerFacts.value = { offerSeen: !!view.settings.dbOfferSeen, hadCastleBefore: lastSeen !== null, hasFolder: !!view.settings.memoryFolder }
    companion.value = view.companionLabel
    cli.value = view.settings.cli
    memoryFolder.value = view.settings.memoryFolder ?? ''
    memberName.value = view.settings.memberName ?? ''
    rooms.value = view.settings.rooms ?? {}
    barClock.value = { enabled: !!view.settings.displayClock, format: view.settings.clockFormat ?? '24h' }
    usageCard.value = view.settings.showUsageCard !== false
    wallpaperMotion.value = view.settings.livingWallpaper !== false
    wallpaperSound.value = view.settings.wallpaperSound !== false
    widgetPrefs.value = { widgetsOff: view.settings.widgetsOff ?? [], widgetsOn: view.settings.widgetsOn ?? [], widgetSizes: view.settings.widgetSizes ?? {}, widgetPlaces: view.settings.widgetPlaces ?? {}, widgetGrid: view.settings.widgetGrid ?? {}, widgetSnap: view.settings.widgetSnap !== false }
    tabOrder.value = view.settings.tabOrder ?? []
    pins.value = cleanPins(view.settings.pinnedRooms ?? DEFAULT_PINS)
    roomGroups.value = view.settings.roomGroups ?? null
    browserOpens.value = view.settings.browserOpens === 'castle' ? 'castle' : 'window'
    scriptoriumLayout.value = view.settings.scriptoriumLayout === 'studio' ? 'studio' : 'classic'
    updateByItself.value = valueOf(view.settings, 'updateByItself')
    dreams.night.value = valueOf(view.settings, 'dreamAtNight')
    // back to its own window: the room closes (its pages were closed by Settings)
    if (browserOpens.value !== 'castle') {
      browserOpened.value = false
      if (active.value === 'browser') active.value = 'home'
    }
    try {
      savedKeys.value = (await keyStatus()).filter((k) => k.set).map((k) => k.name)
    } catch {
      // the keys stay as they were
    }
    if (!view.settings.setupDone) {
      setupOpen.value = true
      setupReopened.value = false
    }
    wanted = view.settings.theme ?? DEFAULT_THEME_ID
  } catch {
    // Outside Castle's window (a browser preview): defaults.
  }
  loaderEnd('settings')
  loaderBegin('themes', 'Choosing your theme', `themes/${wanted}`)
  let folders = []
  try {
    folders = await loadUserThemes()
  } catch {
    // Built-in themes only.
  }
  // dev only: ?theme=<id> shows a theme in a browser check
  const devTheme = import.meta.env.DEV ? new URLSearchParams(location.search).get('theme') : null
  if (devTheme) wanted = devTheme
  const all = [...builtInThemes(), ...fromUserFolders(folders).themes]
  const chosen = chooseTheme(all, wanted)
  theme.value = chosen.theme
  themeNotice.value = chosen.notice
  applyTheme(chosen.theme)
  loaderRemember(chosen.theme)
  loaderEnd('themes')
  if (!setupOpen.value) checkWhatsNew(lastSeen)
}

function openSettings(section = 'companion') {
  settingsSection.value = typeof section === 'string' ? section : 'companion'
  settingsOpen.value = true
}

// A tab dragged into a new place (or moved with Alt+arrow): the order covers every tab, the hidden
// rooms too, so a room switched back on returns to where the member left it.
async function reorderTabs({ from, to }) {
  const ids = orderTabs(allTabs, tabOrder.value).map((t) => t.id)
  const next = moveTab(ids, from, to)
  if (next === ids) return
  tabOrder.value = next
  try {
    const { settings } = await getSettings()
    await saveSettings({ ...settings, tabOrder: next })
  } catch {
    // outside Castle's window: the order holds until the page reloads
  }
}

// Esc in APPS: back to the room it was opened from (HOME if that room is gone).
function closeLauncher() {
  active.value = tabs.value.some((t) => t.id === previousRoom.value) ? previousRoom.value : 'home'
}
// Ctrl+K (Cmd+K on a Mac) opens APPS from anywhere, and closes it again. DEV is left alone: in a terminal
// Ctrl+K is the shell's own "delete to the end of the line", and a sheet over Castle keeps the keyboard.
function onLauncherKey(event) {
  if (!opensLauncher(event, { room: active.value, sheetOpen: settingsOpen.value || sentinelOpen.value || backupOpen.value })) return
  event.preventDefault()
  // In APPS, Ctrl+K puts the cursor in the search box (Esc is what leaves APPS); from another room it opens APPS with the cursor there.
  if (active.value === 'launcher') launcherView.value?.focusSearch()
  else { launcherSearch.value = true; active.value = 'launcher' }
}

// A room opened from APPS. A pinned room is just a tab; any other room shows as a tab while it is open.
function openRoom(id) {
  active.value = id
  marks.value = marks.value.filter((m) => m !== id)
}

// The pin on a tile (or in Settings): the room joins or leaves the top bar.
async function pinRoom({ id, on }) {
  const next = setPinned(pins.value, id, on, allTabs.map((t) => t.id))
  pins.value = next
  try {
    const { settings } = await getSettings()
    await saveSettings({ ...settings, pinnedRooms: next })
  } catch {
    // outside Castle's window: the pins hold until the page reloads
  }
}

function openKeys() {
  openSettings('keys')
}

// THEME's own saves (the main theme, and the diary/story/profile looks) go through here too, so
// every settingsStamp listener (HOME's PROFILE tab among them) hears about them the same as a
// save from Settings does.
async function themeChanged() {
  await loadSettingsAndTheme()
  settingsStamp.value += 1
}

async function settingsSaved() {
  await loadSettingsAndTheme()
  settingsStamp.value += 1
  // the database may have been installed, started or moved into from Settings
  loadDatabase()
  loadHome()
}

function openSetup() {
  setupReopened.value = true
  setupOpen.value = true
}

async function setupDone() {
  setupOpen.value = false
  // the setup's last step already showed the database panel: the one-time offer is not asked again
  try {
    const { settings } = await getSettings()
    if (!settings.dbOfferSeen) await saveSettings({ ...settings, dbOfferSeen: true })
  } catch {
    // outside Castle's window
  }
  await loadSettingsAndTheme()
  settingsStamp.value += 1
}

// The member's local date, so "days" count in their own time.
function today() {
  const d = new Date()
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
}

async function loadHome() {
  memoryStamp.value += 1
  try {
    home.value = await memoryHome(today())
    avatar.value = await avatarGet()
  } catch {
    // outside Castle's window
  }
  // a hidden room may not stay open
  if (active.value !== 'launcher' && !tabs.value.some((t) => t.id === active.value)) active.value = 'home'
}

async function loadDatabase() {
  try {
    const status = await dbStatus()
    databaseBytes.value = status.downloadBytes
    databaseSource.value = status.source ?? 'download'
    database.value = { engine: status.engine, memory: await dbMemory(), place: await dbPlace().catch(() => null) }
  } catch {
    database.value = null
    return
  }
  // asked once, after "What's new" has had its turn
  if (!whatsNew.value && !databaseOffer.value && shouldOffer({ ...offerFacts.value, setupOpen: setupOpen.value }, database.value.engine, database.value.memory)) {
    databaseOffer.value = true
  }
}

function closeDatabaseOffer() {
  databaseOffer.value = false
  offerFacts.value = { ...offerFacts.value, offerSeen: true }
  loadDatabase()
  loadHome()
}

// The DATABASE card: Start runs here; everything else opens Settings > Database.
async function onDatabaseCard(action) {
  if (action === 'start') {
    try {
      await dbStart()
    } catch {
      openSettings('database')
    }
    await loadDatabase()
    loadHome()
    return
  }
  openSettings('database')
}

async function loadBackup() {
  try {
    backup.value = await backupStatus()
  } catch {
    backup.value = null
  }
}

// A project or diary card opens its page in the DIARY or PROJECTS room.
function openMemoryFile(file) {
  if (!file) return
  // a page of the database opens under db/project/... or db/diary/...
  const room = file.startsWith('projects/') || file.startsWith('db/project/') ? 'projects' : 'diary'
  if (!tabs.value.some((t) => t.id === room)) return
  roomFile.value = file
  active.value = room
}

async function onBackupCard(mode) {
  if (mode === 'setup') {
    backupOpen.value = true
    return
  }
  try {
    backup.value = await backupNow()
  } catch {
    backupOpen.value = true
  }
}

// Castle's own Node, when the computer has none new enough: the start-up screen shows the download
async function prepareHelpers() {
  const mb = (bytes) => (bytes / 1048576).toFixed(1)
  const stop = await onNodeInstall(({ done, total }) => loaderBegin('helpers', 'Downloading the helpers once', `${mb(done)} / ${mb(total)} MB`)).catch(() => null)
  try {
    await nodePrepare()
  } finally {
    stop?.()
  }
}

let refresh
let stopBackupEvents
// The rooms in a window of their own (room_window.rs): each leaves a card here and is not drawn in
// this window until it comes back.
const roomsOut = ref([])
const roomMoving = ref(false)
const roomNotice = ref('')
watch([active, () => paint.dirty, () => paint.busy], () => (roomNotice.value = ''))
const roomMove = computed(() => moveButton(active.value, roomsOut.value, activeLabel.value))
let stopRoomWindow
async function moveRoom(room, out) {
  if (roomMoving.value) return
  if (room === 'studio' && out && (paint.dirty || paint.busy) && !roomsOut.value.includes('studio')) {
    roomNotice.value = paint.dirty
      ? "Save your painting in PAINT first. STUDIO's own window starts without it."
      : `${companion.value} is still drawing in PAINT. Move STUDIO when it is done.`
    return
  }
  roomMoving.value = true
  try {
    await (out ? roomWindowOpen(room) : roomWindowClose(room))
  } catch {
    // the room stays where it is
  } finally {
    roomMoving.value = false
  }
}
let stopStoryEvents
let stopProviderEvents
let stopOpenChat
let stopOpenRoom
let stopOpenChatRoom
onMounted(async () => {
  startHeartbeat(() => active.value)
  readGate()
  window.addEventListener('castle-member-changed', readGate)
  // the rooms Kiyo opens for each type can change on his desk: read again every half hour
  setInterval(readGate, 30 * 60 * 1000)
  // rooms that came as packs; Settings > Rooms says when they change (install, remove)
  loadPacks()
  window.addEventListener('castle-packs-changed', loadPacks)
  onBrowserPutInChat((url) => {
    active.value = 'home'
    homePanel.value?.addText(url)
  }).catch(() => null)
  onBrowserUnread(heardBrowserUnread).catch(() => null)
  onBrowserShowRoom(() => {
    if (browserOpens.value === 'castle') active.value = 'browser'
  }).catch(() => null)
  window.addEventListener('keydown', onArrangeKey)
  window.addEventListener('keydown', onLauncherKey)
  // HOME's grid follows the window and the chat panel's width
  homeWatch = typeof ResizeObserver === 'function' ? new ResizeObserver(measureHome) : null
  if (homeEl.value) homeWatch?.observe(homeEl.value)
  if (homePanel.value?.$el instanceof Element) homeWatch?.observe(homePanel.value.$el)
  window.addEventListener('resize', measureHome)
  measureHome()
  window.addEventListener('castle-dev-chips', heardDevChips)
  window.addEventListener('castle-open-dev', openDevTab)
  stopProviderEvents = await onProviderChanged(async () => { await settingsSaved(); window.dispatchEvent(new Event('castle-provider-changed')) }).catch(() => null)
  stopOpenChat = await onOpenChat(() => {
    active.value = 'chat'
    marks.value = marks.value.filter((m) => m !== 'chat')
  }).catch(() => null)
  // a notification clicked: its room, if that room is on offer
  stopOpenRoom = await onOpenRoom((room) => {
    if (typeof room === 'string' && tabs.value.some((t) => t.id === room)) {
      active.value = room
      marks.value = marks.value.filter((m) => m !== room)
    }
  }).catch(() => null)
  // a CHAT alert clicked names its chat room: CHAT opens (the page itself switches to that room)
  stopOpenChatRoom = await listen('castle-open-chat-room', (event) => {
    // remembered first, so a CHAT page that has not opened yet this run lands in that room
    const room = typeof event?.payload === 'string' ? event.payload : event?.payload?.room
    if (room) { try { localStorage.setItem('castle.chat.room', room) } catch {} }
    if (tabs.value.some((t) => t.id === 'chat')) {
      active.value = 'chat'
      marks.value = marks.value.filter((m) => m !== 'chat')
    }
  }).catch(() => null)
  alertActiveRoom(active.value).catch(() => {})
  // the start-up screen reports what is loading, then goes when it is all in (or after a wait too long)
  // a room switched off is not prepared; settings and the theme are two pieces, then one per room
  await loadSettingsAndTheme()
  const roomOn = (id) => rooms.value[id] !== false
  const rooms_ = ['studio', 'library', 'appearance', 'world', 'automations', 'calendar'].filter(roomOn)
  loaderExpect(2 + 4 + rooms_.length)
  // each piece has its own limit, so one slow piece (the internet, a first run) never holds the rest
  const piece = (id, label, file, work, limit = 25000) => {
    loaderBegin(id, label, file)
    const work_ = Promise.resolve().then(work).catch(() => {})
    return Promise.race([work_, new Promise((resolve) => setTimeout(resolve, limit))]).finally(() => loaderEnd(id))
  }
  const folder = memoryFolder.value.split(String.fromCharCode(92)).join('/').split('/').filter(Boolean).pop() ?? ''
  const loading = Promise.allSettled([
    piece('memory', 'Reading your memory', folder, loadHome),
    piece('backup', 'Checking the backup', 'backup status', loadBackup),
    piece('database', 'Waking the memory database', 'memory database', loadDatabase),
    // the helpers' Node: the member's own when new enough, else Castle's own, downloaded once; a
    // download still running when the screen leaves carries on, and the helpers work once it lands
    piece('helpers', 'Getting the helpers ready', 'Node', prepareHelpers, 20000),
    roomOn('studio') && piece('studio', "Preparing STUDIO's gallery", 'media-generation/', () => prepareStudio((done, total) => loaderBegin('studio', 'Making small copies of your pictures', `${done} / ${total}`))),
    roomOn('appearance') && piece('appearance', 'Hanging up the wardrobe', 'appearance/', () => prepareAppearance((done, total) => loaderBegin('appearance', 'Making small copies of the wardrobe', `${done} / ${total}`))),
    roomOn('world') && piece('world', 'Counting the screens and worlds', 'screens and worlds', prepareWorld, 8000),
    roomOn('automations') && piece('automations', 'Preparing AUTOMATIONS', 'scheduled jobs', prepareAutomations, 8000),
    roomOn('calendar') && piece('calendar', 'Preparing CALENDAR', 'dated things', prepareCalendar, 8000),
    roomOn('library') && piece('library', "Opening LIBRARY's shelves", 'my books and the Spiral Library', prepareLibrary, 8000),
  ].filter(Boolean))
  // long enough for a first start to make a large gallery's small copies; after that it is quick
  await Promise.race([loading, new Promise((resolve) => setTimeout(resolve, 25000))])
  loaderDone()
  // the memory changes as the companion writes: read it again every minute
  const automationRefresh = () => { if (rooms.value.automations) prepareAutomations().catch(() => {}) }; automationRefresh()
  refresh = setInterval(() => { loadHome(); if (database.value?.engine?.state === 'stopped') loadDatabase(); if (rooms.value.automations) prepareAutomations().catch(() => {}); if (rooms.value.calendar) refreshCalendarCard(); refreshPending() }, 60000)
  try {
    stopAutomations = await onAutomations(() => { if (rooms.value.automations) prepareAutomations().catch(() => {}) })
    stopCalendar = await onCalendar(() => { if (rooms.value.calendar) refreshCalendarCard() })
    stopBackupEvents = await onBackupDone(() => loadBackup())
    stopRoomWindow = await onRoomWindow((moved) => {
      roomsOut.value = outAfter(roomsOut.value, moved)
      if (moved?.room === 'studio' && moved.out) letGo()
    })
    roomsOut.value = outAfter(await roomWindows().catch(() => []), null)
    roomWindowsRestore().catch(() => {})
    stopStoryEvents = await onStoryOutput(() => {
      if (active.value !== 'story' && !marks.value.includes('story')) marks.value = [...marks.value, 'story']
    })
  } catch {
    // outside Castle's window
  }
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onArrangeKey)
  window.removeEventListener('keydown', onLauncherKey)
  homeWatch?.disconnect()
  window.removeEventListener('resize', measureHome)
  window.removeEventListener('castle-dev-chips', heardDevChips)
  window.removeEventListener('castle-open-dev', openDevTab)
  stopAutomations?.()
  stopCalendar?.()
  stopProviderEvents?.()
  stopOpenChat?.()
  stopOpenRoom?.()
  stopOpenChatRoom?.()
  clearInterval(refresh)
  stopBackupEvents?.()
  stopRoomWindow?.()
  stopStoryEvents?.()
})
watch(settingsStamp, () => {
  loadHome()
  loadBackup()
  loadDatabase()
})
</script>

<template>
  <div class="castle">
    <TopBar
      :tabs="barTabs"
      :active="active"
      :display-clock="barClock.enabled"
      :version="appVersion"
      :clock-format="barClock.format"
      :marks="barMarks"
      :mark-titles="{ story: 'The story has new lines', chat: 'New in the room', launcher: 'Something new is waiting in a room', browser: browserUnread.title ? `New in your tabs: ${browserUnread.title}` : 'New in your tabs' }"
      :counts="{ browser: browserUnread.count, dev: devUnseen }"
      @select="active = $event; marks = marks.filter((m) => m !== $event)"
      :move="roomMove"
      @move="moveRoom(active, !roomMove?.out)"
      @reorder="reorderTabs"
      @settings="openSettings"
      @sentinel="sentinelOpen = true"
      @guide="guide = active"
      @hide="hideCastle().catch(() => {})"
    />
    <main class="screen">
      <div v-show="active === 'home'" ref="homeEl" class="home" @wheel.passive="onHomeWheel" :class="[theme?.widgetStyle ?? 'glass', skinClass(theme), { arranging, still: !wallpaperMotion || active !== 'home' }]">
        <UsageReveal v-if="theme?.usageReveal" :theme="theme" :visible="active === 'home'" />
        <ThemeMotion v-if="theme?.motion" :theme="theme" :visible="active === 'home'" :enabled="wallpaperMotion" />
        <ThemeVideo v-if="theme?.motionVideoUrl" :theme="theme" :visible="active === 'home'" :enabled="wallpaperMotion" />
        <ThemeSound v-if="theme?.motionSoundUrl" :theme="theme" :visible="active === 'home'" :enabled="wallpaperSound" />
        <ThemeScene v-if="theme?.scene" :theme="theme" :visible="active === 'home'" :enabled="wallpaperMotion" :sound="wallpaperSound" @failed="themeNotice = $event" />
        <QuotaGlow v-if="theme?.quotaGlow" :theme="theme" :visible="active === 'home'" />
        <HomeOrbs :packs="packList" :theme="theme" :visible="active === 'home'" />
        <StandDials v-if="theme?.standDials && isOn('gauges', widgetPrefs)" :theme="theme" :visible="active === 'home'" :close-look="closeLook" @close="powerDown('gauges')" />
        <TerminalPanel
          ref="homePanel"
          :settings-stamp="settingsStamp"
          :companion="companion"
          :cli="cli"
          @settings="openSettings"
          @setup="openSetup"
          @replied="homeReplies++"
        >
          <template #header="{ running, busy }"><CompanionHeader :name="companion" :avatar="avatar" :running="running" :busy="busy" /></template>
        </TerminalPanel>
        <div ref="gridEl" class="widget-grid" :class="{ snap: snapOn, free: !snapOn }" :style="px(gridBox)">
        <div class="grid-canvas" :style="gridCanvasStyle">
        <div v-for="g in guideCells" :key="g.key" class="grid-guide" :style="px(g)" aria-hidden="true"></div>
        <div
          v-for="id in shownWidgets"
          :key="id"
          class="widget-slot"
          :data-widget="id"
          :class="{ movable: arranging && !gridNarrow, moving: drag?.id === id }"
          :style="slotStyle(id)"
          @pointerdown="startDrag($event, id)"
          @pointermove="moveDrag"
          @pointerup="endDrag"
          @pointercancel="endDrag"
        >
          <component :is="CompanyCard" v-if="id === 'company' && CompanyCard" @open="active = 'company'" />
          <ClockWidget v-else-if="id === 'clock'" :size="widgets.clock?.size ?? 'm'" :format="barClock.format" />
          <GaugeWidget v-else-if="id === 'gauges'" />
          <WeatherWidget v-else-if="id === 'weather'" />
          <SolatWidget v-else-if="id === 'solat'" />
          <PetWidget v-else-if="id === 'pet'" :visible="active === 'home'" :replies="homeReplies" />
          <MusicWidget v-else-if="id === 'music'" :visible="active === 'home'" :theme="theme" :studio="tabs.some((t) => t.id === 'music')" @studio="openRoom('music')" />
          <DisksWidget v-else-if="id === 'disks'" />
          <SentinelWidget v-else-if="id === 'sentinel'" @open="sentinelOpen = true" />
          <AutomationsWidget v-else-if="id === 'automations'" :data="automations" @open="active = 'automations'" />
          <CalendarWidget v-else-if="id === 'calendar'" :data="calendarCard" @open="active = 'calendar'" />
          <DreamsWidget v-else-if="id === 'dreams'" />
          <SweepWidget v-else-if="id === 'sweep'" :theme-look="theme?.sweep?.look ?? ''" />
          <UsageWidget v-else-if="id === 'usage'" :stamp="settingsStamp" />
          <CreditWidget v-else-if="isCreditWidget(id)" :widget="id" />
          <HomeCards v-else :kind="id" :data="home" :backup="backup" :database="database" @open="openMemoryFile" @changed="loadHome" @backup="onBackupCard" @database="onDatabaseCard" />
          <button
            v-if="!arranging"
            type="button"
            class="widget-close"
            :class="`is-${closeLook.icon}`"
            :data-tip="closeLook.label"
            :aria-label="`Switch off ${widgetName(id)}`"
            @pointerdown.stop
            @click.stop="powerDown(id)"
          >
            <svg v-if="closeLook.icon === 'power'" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3.5v8" /><path d="M6.6 7.2a7.5 7.5 0 1 0 10.8 0" /></svg>
            <svg v-else viewBox="0 0 24 24" aria-hidden="true"><path d="M6.5 6.5l11 11M17.5 6.5l-11 11" /></svg>
          </button>
          <div v-if="arranging && !gridNarrow && cellOf[id]" class="cell-tools" @pointerdown.stop>
            <span class="cell-size">{{ +cellOf[id].w.toFixed(2) }}×{{ +cellOf[id].h.toFixed(2) }}</span>
            <button
              v-for="c in sizeChoices(id, snapOn)"
              :key="c.key"
              :disabled="!c.ok"
              :aria-pressed="chosenSize(id, cellOf[id], snapOn) === c.key"
              :title="c.ok ? `${c.label}` : `Too small for this widget`"
              @click="sizeWidget(id, c.w, c.h)"
            >{{ c.label }}</button>
          </div>
          <div v-if="arranging && !gridNarrow" class="cell-handle" title="Drag to resize" aria-hidden="true" @pointerdown.stop="startDrag($event, id, 'resize')"></div>
        </div>
        </div>
        </div>
        <button v-if="!arranging" class="manage-widgets" @click="openSettings('widgets')">Manage widgets</button>
        <div v-if="arranging" class="arrange-bar" role="toolbar" aria-label="Arrange HOME">
          <span v-if="gridNarrow">HOME is narrower here, so your layout shows in {{ gridCols }} columns. Make Castle's window wider to arrange it.</span>
          <span v-else-if="snapOn">Drag a widget or its corner. It goes by whole cells and never covers another.</span>
          <span v-else>Drag a widget or its corner anywhere. Cards may overlap while Snap to grid is off.</span>
          <label class="snap-switch"><input type="checkbox" :checked="snapOn" @change="setSnap($event.target.checked)" /> Snap to grid</label>
          <button v-if="snapOn && !gridNarrow" title="Move cards up into the gaps above them" @click="tidyWidgets">Tidy up</button>
          <button @click="resetWidgets">Reset the layout</button>
          <button class="primary" @click="arranging = false">Done</button>
        </div>
      </div>
      <AppsView v-if="active === 'apps'" class="room" />
      <p v-if="roomNotice" class="room-notice" role="alert">{{ roomNotice }}</p>
      <RoomOutCard v-if="roomsOut.includes(active)" :name="activeLabel || active.toUpperCase()" :busy="roomMoving" @back="moveRoom(active, false)" @show="moveRoom(active, true)" />
      <MyProfileView v-if="active === 'myprofile'" :companion="companion" @settings="openSettings('database')" />
      <ChatRoomView v-show="active === 'chat'" v-if="chatOpened && !roomsOut.includes('chat')" :visible="active === 'chat'" :companion="companion" :settings-stamp="settingsStamp" @settings="openSettings" @renamed="settingsSaved" @fresh="!marks.includes('chat') && (marks = [...marks, 'chat'])" />
      <BrowserWindow v-if="browserOpens === 'castle' && browserOpened" v-show="active === 'browser'" embedded :visible="active === 'browser' && !settingsOpen && !sentinelOpen && !backupOpen" />
      <DevView v-show="active === 'dev'" v-if="devOpened && !roomsOut.includes('dev')" :visible="active === 'dev'" :companion="companion" :cli="cli" :settings-stamp="settingsStamp" :wanted="devWanted" @tab="devSlot = $event" @settings="openSettings" @setup="openSetup" />
      <WorldView v-if="active === 'world'" :active="active === 'world'" :companion="companion" @show-chat="active = 'home'" />
      <StoryView :key="`story-${roomKeys.story ?? 0}`" v-show="active === 'story'" v-if="storyOpened && !roomsOut.includes('story')" :companion="companion" :member="memberName" :cli="cli" :visible="active === 'story'" />
      <WorldsmithView :key="`worldsmith-${roomKeys.worldsmith ?? 0}`" v-show="active === 'worldsmith'" v-if="worldsmithOpened && !roomsOut.includes('worldsmith')" :companion="companion" :cli="cli" :visible="active === 'worldsmith'" />
      <ScriptoriumView :key="`scriptorium-${roomKeys.scriptorium ?? 0}`" v-show="active === 'scriptorium'" v-if="scriptoriumOpened && !roomsOut.includes('scriptorium')" :layout="scriptoriumLayout" :companion="companion" :cli="cli" :visible="active === 'scriptorium'" />
      <AppearanceView v-if="active === 'appearance'" :companion="companion" :stamp="memoryStamp" @keys="openKeys" />
      <StudioView :key="`studio-${roomKeys.studio ?? 0}`" v-show="active === 'studio'" v-if="studioOpened && !roomsOut.includes('studio')" :companion="companion" :stamp="memoryStamp" :visible="active === 'studio'" @keys="openKeys" />
      <PhotoView :key="`photo-${roomKeys.photo ?? 0}`" v-show="active === 'photo'" v-if="photoOpened && !roomsOut.includes('photo')" :companion="companion" :cli="cli" :visible="active === 'photo'" />
      <MusicStudioView :key="`music-${roomKeys.music ?? 0}`" v-show="active === 'music'" v-if="musicOpened && !roomsOut.includes('music')" :companion="companion" :cli="cli" :visible="active === 'music'" @keys="openKeys" />
      <ThemeView v-if="active === 'theme'" :companion="companion" @changed="themeChanged" @show-chat="active = 'home'" />
      <MemoryRoom v-if="['diary', 'projects'].includes(active)" :room="active" :stamp="memoryStamp" :open-file="roomFile" />
      <LibraryView v-if="active === 'library'" :companion="companion" :stamp="memoryStamp" :research="canResearch(gate)" :edition-name="edition.name" :star-rooms="gate.gate && gate.open ? ['home', ...(gate.rooms ?? [])] : null" />
      <MarketView v-if="active === 'market'" :companion="companion" />
      <AutomationsView v-if="active === 'automations'" @settings="openSettings" />
      <LauncherView v-if="active === 'launcher'" ref="launcherView" :search-on-open="launcherSearch" :tabs="tabs" :pins="pins" :badges="badges" :current="active" :arrangement="roomGroups" @open="openRoom" @pin="pinRoom" @close="closeLauncher" />
      <CalendarView v-if="active === 'calendar'" @open="(room) => (active = room)" />
      <CommandView v-if="active === 'command'" :companion="companion" :cli="cli" :settings-stamp="settingsStamp" :visible="active === 'command'" />
      <FinanceView v-if="active === 'finance'" :companion="companion" />
      <component :is="CompanyRoom" v-if="CompanyRoom && active === 'company'" />
      <PackRoom v-if="isPackRoom(active)" :key="active" :id="packIdOf(active)" @open="(room) => (active = room)" />
      <MessagingView v-if="active === 'messaging'" :companion="companion" />
      <div v-if="!BUILT.has(active) && !isPackRoom(active)" class="room-soon">
        <p>{{ activeLabel }}</p>
      </div>
      <p v-if="themeNotice" class="theme-notice">{{ themeNotice }}</p>
      <SettingsView
        v-if="settingsOpen"
        :section="settingsSection"
        :theme-id="theme?.id ?? ''"
        :theme-name="theme?.name ?? ''"
        :theme-widgets="widgets"
        @arrange="settingsOpen = false; arrange()"
        :version="updateInfo?.version ?? ''"
        :update-line="updateInfo?.message ?? ''"
        @close="settingsOpen = false"
        @saved="settingsSaved"
        @setup="settingsOpen = false; openSetup()"
        @whatsnew="showWhatsNew"
        @guide="settingsOpen = false; guide = active"
        @open-room="(room) => { settingsOpen = false; if (tabs.some((t) => t.id === room)) active = room }"
      />
      <WhatsNew v-if="whatsNew" :version="whatsNew.version" :sections="whatsNew.sections" @close="whatsNew = null; loadDatabase()" />
      <GuideSheet v-if="guide !== null" :room="guide" @close="guide = null" />
      <DatabaseOffer v-if="databaseOffer" :companion="companion" :download-bytes="databaseBytes" :source="databaseSource" @close="closeDatabaseOffer" @changed="loadHome" />
      <ModalSheet v-if="backupOpen" tag="BACKUP" title="Keep the memory safe" @close="backupOpen = false; loadBackup()">
        <BackupPanel :companion="companion" />
      </ModalSheet>
      <ModalSheet v-if="sentinelOpen" tag="SENTINEL" title="Keeping watch" @close="sentinelOpen = false">
        <SentinelSheet @settings="sentinelOpen = false; openSettings('sentinel')" />
      </ModalSheet>
      <NoticeToasts @keys="openKeys" />
      <MeterAlert />
      <ReportHost :room="activeLabel" :rooms="tabs.map((t) => t.label)" :quiet="setupOpen || settingsOpen" />
      <AmbientMusic />
      <UpdateChip :auto="updateByItself" @status="updateInfo = $event" @about="openSettings('about')" />
      <LinkMenu />
      <DreamsHost :companion="companion" />
      <SweepSheetHost :theme-look="theme?.sweep?.look ?? ''" />
      <SetupView v-if="setupOpen" :reopened="setupReopened" @done="setupDone" @close="setupOpen = false" />
    </main>
    <EditionGate v-if="gate.gate && !gate.open" :problem="gate.problem ?? ''" @opened="readGate" />
  </div>
</template>

<style>
:root {
  --bar-height: 48px;
  --background: #050b1f;
  --bar-background: rgba(6, 12, 34, 0.92);
  --line: rgba(150, 190, 255, 0.34);
  --text: #eef3ff;
  --text-dim: #a6b8de;
  --accent: #8fb8ff;
  --hover: rgba(150, 190, 255, 0.14);
  --panel-background: rgba(10, 20, 52, 0.78);
  --widget-background: rgba(12, 24, 60, 0.62);
  --glass-blur: 14px;
  --good: #8fe3b8;
  --warn: #ffd59a;
  --bad: #ff9aa8;
  --wallpaper: none;
  --wallpaper-position: center;
  /* Native controls follow the theme. A theme may set any of these in its "colors" like any other
     variable; none is needed, the defaults below read the theme's own colours. */
  --scrollbar-thumb: var(--line); /* the draggable part of every scrollbar */
  --scrollbar-track: transparent; /* the groove behind it */
  --scrollbar-width: thin; /* thin, auto (wider) or none (hidden) */
  --control-accent: var(--accent); /* checkboxes, radio buttons and sliders */
  --color-scheme: dark; /* dark or light: native pickers, spin buttons and text selection */
}

:root {
  color-scheme: var(--color-scheme);
  accent-color: var(--control-accent);
}

/* every scroller, also the ones no component styles itself */
* {
  scrollbar-width: var(--scrollbar-width);
  scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);
}

html,
body,
#app {
  height: 100%;
  margin: 0;
  overflow: hidden;
}

body {
  background: var(--background);
  color: var(--text);
  font-family: -apple-system, 'Segoe UI', system-ui, sans-serif;
}

.castle {
  display: flex;
  flex-direction: column;
  height: 100%;
  background-color: var(--background);
  background-image: var(--wallpaper);
  background-position: var(--wallpaper-position);
  background-size: cover;
  background-repeat: no-repeat;
}

.screen {
  position: relative;
  flex: 1;
  min-height: 0;
}

.home {
  position: absolute;
  inset: 0;
}

.widget-slot {
  position: absolute;
  box-sizing: border-box;
}

/* HOME's grid beside the chat panel (W4): it scrolls when the cards are taller than HOME, and
   lets every press on its empty part through to what is behind it. */
.widget-grid {
  position: absolute;
  overflow-x: hidden;
  overflow-y: auto;
  pointer-events: none;
}

.widget-grid .grid-canvas {
  position: relative;
}

.widget-grid .widget-slot {
  pointer-events: auto;
}

/* A card fills its cells and scrolls inside; the theme's widgetScale sizes its text, not its cells. */
.home .widget-grid .widget-slot > .widget {
  --s: var(--content-scale, 1);
  box-sizing: border-box;
  width: calc(100% / var(--s));
  height: calc(100% / var(--s));
  min-width: 0;
  max-width: none;
  min-height: 0;
  overflow: auto; /* no overscroll containment: at its end a card hands the wheel on to the grid (#123) */
  transform: scale(var(--s));
  transform-origin: top left;
}

/* TODAY and PROJECTS: the list takes the card's height instead of its four-row cap */
.home .widget-grid .widget-slot > .widget.card.today,
.home .widget-grid .widget-slot > .widget.card.projects {
  display: flex;
  flex-direction: column;
}
.home .widget-grid .widget-slot > .widget.card ul.scroll {
  max-height: none;
  flex: 1 1 auto;
  min-height: 0;
  /* on HOME the list fills its card: a wheel at the list's end goes on to the grid, so the cards
     below HOME can be reached (a member's report, Dec 12 2026) */
  overscroll-behavior: auto;
}

.grid-guide {
  position: absolute;
  border: 1px dashed color-mix(in srgb, var(--accent) 35%, transparent);
  border-radius: 12px;
  pointer-events: none;
}

.cell-tools {
  position: absolute;
  left: 6px;
  bottom: 6px;
  z-index: 2;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  max-width: calc(100% - 34px);
  padding: 3px 4px;
  border-radius: 8px;
  background: var(--panel-background);
  border: 1px solid var(--line);
  -webkit-backdrop-filter: blur(var(--glass-blur)); backdrop-filter: blur(var(--glass-blur));
  font-size: 0.72rem;
}

.widget-slot.movable > .cell-tools,
.widget-slot.movable > .cell-handle {
  pointer-events: auto;
}

/* The close button in a widget's corner: dim until the card is hovered, the danger colour on its own
   hover, with its label as a small tip below. The theme's skin dresses it (themes/skins.css). */
.widget-slot > .widget-close {
  position: absolute;
  top: 6px;
  right: 6px;
  z-index: 3;
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  padding: 0;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: color-mix(in srgb, var(--panel-background) 85%, transparent);
  color: var(--accent);
  opacity: 0.45;
  cursor: pointer;
  transition: opacity 0.15s, color 0.15s, border-color 0.15s, box-shadow 0.15s;
}
.widget-close svg {
  width: 14px;
  height: 14px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
}
.widget-slot:hover > .widget-close,
.widget-slot:focus-within > .widget-close {
  opacity: 1;
  box-shadow: 0 0 8px color-mix(in srgb, var(--accent) 45%, transparent);
}
.widget-slot > .widget-close:hover,
.widget-slot > .widget-close:focus-visible {
  outline: none;
  color: var(--danger, #ff6b5a);
  border-color: var(--danger, #ff6b5a);
  box-shadow: 0 0 10px color-mix(in srgb, var(--danger, #ff6b5a) 60%, transparent);
}
.widget-close::after {
  content: attr(data-tip);
  position: absolute;
  top: calc(100% + 6px);
  right: 0;
  padding: 3px 8px;
  border: 1px solid var(--line);
  border-radius: 6px;
  background: var(--panel-background);
  color: var(--text);
  font-size: 11px;
  letter-spacing: 0.02em;
  white-space: nowrap;
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.12s;
}
.widget-close:hover::after,
.widget-close:focus-visible::after {
  opacity: 1;
}

.cell-size {
  color: var(--text-dim);
  padding: 0 3px;
  font-variant-numeric: tabular-nums;
}

.cell-tools button {
  font: inherit;
  color: var(--text);
  background: transparent;
  border: 1px solid var(--line);
  border-radius: 6px;
  padding: 1px 6px;
  cursor: pointer;
}

.cell-tools button[aria-pressed='true'] {
  background: var(--accent);
  color: #07142e;
  border-color: transparent;
}

.cell-tools button:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}

.cell-handle {
  position: absolute;
  right: 2px;
  bottom: 2px;
  z-index: 2;
  width: 18px;
  height: 18px;
  cursor: nwse-resize;
  border-right: 3px solid var(--accent);
  border-bottom: 3px solid var(--accent);
  border-radius: 0 0 8px 0;
  touch-action: none;
}

.snap-switch {
  display: flex;
  align-items: center;
  gap: 6px;
  cursor: pointer;
  white-space: nowrap;
}

/* Arrange mode: every widget shows its edge and follows the pointer; nothing inside is pressed. */
.widget-slot.movable {
  cursor: grab;
  outline: 2px dashed color-mix(in srgb, var(--accent) 70%, transparent);
  outline-offset: 4px;
  border-radius: 14px;
  touch-action: none;
}

.widget-slot.movable > * {
  pointer-events: none;
}

/* no text is selected while widgets are arranged; WebKit (macOS) needs its own prefix (from #110) */
.home.arranging {
  -webkit-user-select: none;
  user-select: none;
}

.widget-slot.moving {
  cursor: grabbing;
  -webkit-user-select: none;
  user-select: none;
  z-index: 5;
  opacity: 0.9;
}

.manage-widgets {
  position: absolute;
  right: 18px;
  bottom: 18px;
  z-index: 6;
  font: inherit;
  font-size: 0.85rem;
  color: var(--text);
  background: var(--panel-background);
  border: 1px solid var(--line);
  border-radius: 8px;
  padding: 8px 12px;
  cursor: pointer;
}

.arrange-bar {
  position: absolute;
  left: 50%;
  bottom: 18px;
  transform: translateX(-50%);
  z-index: 6;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 14px;
  background: var(--panel-background);
  border: 1px solid var(--line);
  border-radius: 12px;
  -webkit-backdrop-filter: blur(var(--glass-blur)); backdrop-filter: blur(var(--glass-blur));
  color: var(--text);
  font-size: 0.9rem;
}

.arrange-bar button {
  font: inherit;
  color: var(--text);
  background: var(--hover);
  border: 1px solid var(--line);
  border-radius: 8px;
  padding: 6px 12px;
  cursor: pointer;
}

.arrange-bar button.primary {
  background: var(--accent);
  color: #07142e;
  border-color: transparent;
}

/* Widget frames: glass themes give them a pane, bare themes let the wallpaper show through. */
.home.glass .widget {
  background: var(--widget-background);
  border: 1px solid var(--line);
  border-radius: 14px;
  -webkit-backdrop-filter: blur(var(--glass-blur)); backdrop-filter: blur(var(--glass-blur));
}

.home.bare .widget {
  background: transparent;
  text-shadow: 0 2px 10px rgba(0, 0, 0, 0.55);
}

.room {
  position: absolute;
  inset: 0;
}

.room-soon {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  color: var(--text-dim);
  letter-spacing: 0.3em;
}

.room-notice {
  position: absolute;
  z-index: 30;
  top: 8px;
  right: 12px;
  max-width: calc(100% - 24px);
  margin: 0;
  padding: 8px 14px;
  border: 1px solid var(--warn, #e0b060);
  border-radius: 8px;
  background: linear-gradient(var(--panel-background), var(--panel-background)), var(--background);
}
.theme-notice {
  position: absolute;
  bottom: 12px;
  left: 50%;
  margin: 0;
  padding: 6px 14px;
  font-size: 13px;
  color: #07142e;
  background: var(--warn);
  border-radius: 8px;
  transform: translateX(-50%);
}
</style>

<style scoped>
</style>
