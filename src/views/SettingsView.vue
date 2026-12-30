<script setup>
// Settings: everything setup asked, changeable any time - the memory folder and companion, the
// keys (masked, Show, Test, Remove), quick actions, the room, backup, startup and updates.
// Built to the Settings standard (docs/settings-standard.md): a sidebar in five groups, one page per
// item, groups of rows, one control kit. Toggles, choices and selects save at once and flash
// "Saved ✓"; typed values get Save and Cancel; a failed save says why under its row.
import AlertsPane from './AlertsPane.vue'
import SentinelSettings from './SentinelSettings.vue'
import ComfySettings from './ComfySettings.vue'
import WidgetsView from './WidgetsView.vue'
import { computed, nextTick, onBeforeUnmount, onMounted, provide, ref, watch } from 'vue'
import ModalSheet from '../components/ModalSheet.vue'
import BackupPanel from '../components/BackupPanel.vue'
import DatabasePanel from '../components/DatabasePanel.vue'
import RecallMeaning from '../components/RecallMeaning.vue'
import MemoryCarry from '../components/MemoryCarry.vue'
import HelpersStatus from '../components/HelpersStatus.vue'
import ContributorsWall from '../components/ContributorsWall.vue'
import { edition } from '../components/edition.js'
import { setCastleName, userType } from '../components/usertype.js'
import SettingsPage from '../components/settings/SettingsPage.vue'
import SettingGroup from '../components/settings/SettingGroup.vue'
import SettingRow from '../components/settings/SettingRow.vue'
import SettingSwitch from '../components/settings/SettingSwitch.vue'
import SettingChoice from '../components/settings/SettingChoice.vue'
import SettingConfirm from '../components/settings/SettingConfirm.vue'
import SettingPill from '../components/settings/SettingPill.vue'
import SettingText from '../components/settings/SettingText.vue'
import { ROW_STATUS, createRowStatus } from '../components/settings/rowstatus.js'
import { valueOf } from '../components/settings/settingsDefaults.js'
import { SETTINGS_SECTIONS, pageOf, parseTarget, sectionOf, stepPage, stepSection, subtitleOf } from '../components/settings/settingsnav.js'
import { buildIndex, searchSettings } from '../components/settings/settingsearch.js'
import { isMac } from '../platform.js'
import { openReports } from '../components/reports/store.js'
import { automationProgramPick, automationProgramsSave, getSettings, keyStatus, openUrl, releasesPage, saveSettings, installCopies, problemsRecent } from '../api/castle.js'
import { copiesLine } from '../components/copies.js'
import CompanionPane from './settings/CompanionPane.vue'
import ChatPane from './settings/ChatPane.vue'
import RoomsPane from './settings/RoomsPane.vue'
import KeysPane from './settings/KeysPane.vue'
import VoicePane from './settings/VoicePane.vue'
import EnvironmentPane from './settings/EnvironmentPane.vue'
import ModelsPane from './settings/ModelsPane.vue'
import { SETTINGS_PAGE } from './settings/settingsPage.js'

const props = defineProps({
  // which page opens first, and optionally the row to scroll to: "keys", "chat#pictures"
  section: { type: String, default: 'companion' },
  themeId: { type: String, default: '' },
  themeName: { type: String, default: '' },
  themeWidgets: { type: Object, default: () => ({}) },
  version: { type: String, default: '' },
  updateLine: { type: String, default: '' },
})
const emit = defineEmits(['close', 'saved', 'setup', 'whatsnew', 'open-room', 'arrange', 'guide'])

// The few words that name the computer's own parts: Windows' wording, or the Mac's.
const words = isMac
  ? {
      thisComputer: 'this Mac',
      keysKept: "in your Mac's Keychain",
      moveKeys: '⌥← / ⌥→',
      startWith: 'Open Castle when you log in',
      wakeWhen: 'when Castle opens at log-in',
      minimise: 'Minimise to the Dock',
      minimiseOff: 'Off: the minus button hides Castle to the menu bar icon.',
      minimiseHint: 'The minus button in the top bar then minimises Castle to the Dock, where one click brings it back. With this off, it hides Castle to the menu bar icon.',
    }
  : {
      thisComputer: 'this PC',
      keysKept: 'encrypted by Windows',
      moveKeys: 'Alt+Left / Alt+Right',
      startWith: 'Start Castle with Windows',
      wakeWhen: 'when Castle starts with Windows',
      minimise: 'Minimise to the taskbar',
      minimiseOff: 'Off: the minus button hides Castle to the tray icon.',
      minimiseHint: 'The minus button in the top bar then minimises Castle to the taskbar, where one click brings it back. With this off, it hides Castle to the tray icon.',
    }

// ---------- pages, deep links, row status ----------

const rows = createRowStatus()
provide(ROW_STATUS, rows)

const start = parseTarget(props.section)
const tab = ref(start.page)
const anchor = ref(start.anchor)
const panel = ref(null)

function go(target) {
  const next = parseTarget(target)
  tab.value = next.page
  anchor.value = next.anchor
}
watch(() => props.section, go)

// Search settings: the panes' own words, picked out while Castle is built (scripts/settings-tags.mjs) and read the
// first time the box is used
const query = ref('')
const searchIndex = ref([])
const PANE_TAGS = import.meta.glob(['./settings/*Pane.vue', './SettingsView.vue', './AlertsPane.vue', './SentinelSettings.vue', './ComfySettings.vue', './WidgetsView.vue'], { query: '?settings-tags', import: 'default' })
async function readIndex() {
  if (searchIndex.value.length) return
  const files = Object.fromEntries(await Promise.all(Object.entries(PANE_TAGS).map(async ([path, load]) => [path, await load()])))
  searchIndex.value = buildIndex(files)
}
const found = computed(() => searchSettings(searchIndex.value, query.value))
function openFound(f) {
  query.value = ''
  go(`${f.page}#${f.anchor}`)
}

// the section on the sidebar; a section opens on its first tab
const section = computed(() => sectionOf(tab.value))
function openSection(id) {
  const target = SETTINGS_SECTIONS.find((s) => s.id === id)
  if (target && target.id !== section.value.id) go(target.pages[0].id)
}
function onNavKey(event) {
  const next = stepSection(section.value.id, event.key)
  if (!next) return
  event.preventDefault()
  openSection(next)
  event.currentTarget.querySelector(`[data-section="${next}"]`)?.focus()
}
function onTabKey(event) {
  const next = stepPage(tab.value, event.key)
  if (!next) return
  event.preventDefault()
  tab.value = next
  event.currentTarget.querySelector(`[data-page="${next}"]`)?.focus()
}
// one small line drawing per section (24-unit box, stroked)
const SECTION_ICONS = {
  you: 'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21a8 8 0 0 1 16 0',
  rooms: 'M4 21V9l4-3v3l4-3 4 3V6l4 3v12zM10 21v-5h4v5',
  connect: 'M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1',
  data: 'M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3',
  app: 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-2.9 1.2V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-2.9-1.2l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0-1.2-2.9H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.2-2.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 2.9-1.2V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 2.9 1.2l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0 1.2 2.9H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z',
}

// scroll to and light the row a deep link names, once its page is drawn
async function showAnchor() {
  if (!anchor.value) return
  const id = anchor.value
  anchor.value = ''
  await nextTick()
  const target = panel.value?.querySelector(`[data-setting="${CSS.escape(id)}"]`)
  if (!target) return
  target.scrollIntoView({ block: 'center', behavior: window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' })
  rows.light(id)
}

const settings = ref(null)
const view = ref(null)
const keys = ref([])

const companionLabel = computed(() => settings.value?.companionName ?? 'Your companion')
const subtitle = computed(() => subtitleOf(tab.value, settings.value?.companionName ?? 'your companion'))
const title = computed(() => pageOf(tab.value).label)

// a switch of who the companion thinks with ends while this page is open: the choice shown is the real one again
async function providerChanged() {
  settings.value = (await getSettings()).settings
}
onMounted(() => window.addEventListener('castle-provider-changed', providerChanged))
onBeforeUnmount(() => window.removeEventListener('castle-provider-changed', providerChanged))

async function sentinelChanged() {
  settings.value = (await getSettings()).settings
}

// the ComfyUI page saves its own choices; Studio reads them too, so the rest of Castle is told
async function comfyChanged() {
  settings.value = (await getSettings()).settings
  emit('saved')
}

async function widgetsChanged() {
  settings.value = (await getSettings()).settings
  emit('saved')
}

// ---------- saving ----------

const busy = ref('')
const saving = ref(false)
const problem = ref('')
const done = ref('')
const newAction = ref({ label: '', command: '' })
const locked = computed(() => !!busy.value || saving.value)
// the panes (./settings/*Pane.vue) share the page's state: the settings, the keys, the footer, saving
provide(SETTINGS_PAGE, { settings, view, keys, locked, saving, busy, problem, done, attempt, saveRow, save, rows, companionLabel, words, go, emit: (...args) => emit(...args) })

async function attempt(label, work) {
  problem.value = ''
  done.value = ''
  busy.value = label
  try {
    return await work()
  } catch (reason) {
    problem.value = String(reason?.message ?? reason)
    return null
  } finally {
    busy.value = ''
  }
}

// One row's instant save: the page takes the new settings only once Castle has kept them, so a
// failure leaves the control on its old value and the reason under the row.
// a ruler's own name for their Castle: the top bar says it at once
async function saveCastleName(value) {
  const saved = await saveRow('castle-name', { castleName: value })
  if (saved) setCastleName(saved.settings?.castleName ?? '')
}

async function saveRow(row, patch) {
  const next = { ...settings.value, ...patch }
  saving.value = true
  problem.value = ''
  done.value = ''
  try {
    const saved = await rows.run(row, async () => {
      if (Object.hasOwn(patch, 'automationsCommands')) { await automationProgramsSave(patch.automationsCommands); return getSettings() }
      return saveSettings(next)
    })
    if (saved) {
      view.value = saved
      settings.value = saved.settings
      emit('saved')
    }
    return saved
  } finally {
    saving.value = false
  }
}

// A save that is more than one row (names, the memory folder): its message goes in the footer.
async function save(patch, message = 'Saved.') {
  const next = { ...settings.value, ...patch }
  const saved = await attempt('Saving…', () => saveSettings(next))
  if (saved) {
    view.value = saved
    settings.value = saved.settings
    done.value = message
    emit('saved')
  }
  return saved
}

async function addAutomationProgram() {
  const program = await rows.run('approved-programs', () => automationProgramPick())
  if (program) await saveRow('approved-programs', { automationsCommands: [...(settings.value.automationsCommands || []), program] })
}

// the names the "named" alerts listen for, as the member sees them here (the room name is Rust's)
const namedTip = computed(() => {
  const heard = [settings.value?.memberName, settings.value?.companionName].filter((n) => n && n.trim())
  const list = heard.length ? heard.join(', ') + ', and your name in the room' : 'Your name in the room and your companion\'s name'
  return `${list}, as a whole word, any case. The glow on the CHAT tab still shows every message.`
})
watch(tab, (now) => {
  // the footer speaks for the tab it happened on, never for the next one
  done.value = ''
  problem.value = ''
  showAnchor()
})





// ---------- Quick actions ----------

async function addAction() {
  const a = { label: newAction.value.label.trim(), command: newAction.value.command.trim() }
  if (!a.label || !a.command) return
  if (await saveRow('add-action', { quickActions: [...(settings.value.quickActions ?? []), a] })) newAction.value = { label: '', command: '' }
}

async function removeAction(i) {
  const list = [...settings.value.quickActions]
  list.splice(i, 1)
  await save({ quickActions: list }, 'Button removed.')
}

// another copy of Castle on this PC (install_check.rs), said in About
const copies = ref(null)
// the problems this Castle met (problems.rs): kept on this PC; a client edition sends them to Kiyo
const problems = ref(null)
const problemsLine = computed(() =>
  edition.value.public
    ? 'Tell us what went wrong, see what became of it, and choose whether Castle may report by itself. Nothing is sent before you say so.'
    : 'When something goes wrong, Castle tells Kiyo: the error, the room, the Castle version, the edition and the Windows version. Never your books, chats, files, findings, keys or names.',
)
function problemWhen(at) {
  return new Date(at * 1000).toLocaleString(undefined, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })
}

onMounted(async () => {
  installCopies().then((c) => (copies.value = c)).catch(() => {})
  problemsRecent().then((p) => (problems.value = p)).catch(() => {})
  try {
    view.value = await getSettings()
    settings.value = view.value.settings
    keys.value = await keyStatus()
    showAnchor()
  } catch (reason) {
    problem.value = String(reason)
  }
})
</script>

<template>
  <ModalSheet title="Settings" :body-key="tab" @close="emit('close')">
    <div v-if="settings" class="settings-frame">
     <div class="settings">
      <nav class="sidebar" aria-label="Settings sections">
        <input v-model="query" class="settings-search" type="search" placeholder="Search settings" aria-label="Search settings" @focus="readIndex" @keydown.enter="found[0] && openFound(found[0])" @keydown.escape="query = ''" />
        <div class="sections" @keydown="onNavKey">
        <button
          v-for="s in SETTINGS_SECTIONS"
          :key="s.id"
          class="section"
          :data-section="s.id"
          :aria-current="section.id === s.id ? 'page' : undefined"
          :tabindex="section.id === s.id ? 0 : -1"
          :class="{ active: section.id === s.id }"
          @click="openSection(s.id)"
        >
          <svg class="section-icon" viewBox="0 0 24 24" aria-hidden="true"><path :d="SECTION_ICONS[s.id]" /></svg>
          {{ s.label }}
        </button>
        </div>
      </nav>

      <div id="settings-panel" ref="panel" class="panel" role="tabpanel" :aria-labelledby="`settings-tab-${tab}`" tabindex="0">
        <section v-if="query.trim()" class="search-results" aria-live="polite">
          <p v-if="!found.length" class="search-none">Nothing in Settings matches that.</p>
          <button v-for="f in found" :key="`${f.page}#${f.anchor}#${f.label}`" class="search-hit" @click="openFound(f)">
            <span class="hit-label">{{ f.label }}</span>
            <span class="hit-where">{{ sectionOf(f.page).label }} › {{ f.pageLabel }}<template v-if="f.group"> › {{ f.group }}</template></span>
          </button>
        </section>
        <div v-if="section.pages.length > 1" class="section-tabs" role="tablist" :aria-label="`${section.label} pages`" @keydown="onTabKey">
          <button
            v-for="p in section.pages"
            :id="`settings-tab-${p.id}`"
            :key="p.id"
            role="tab"
            :data-page="p.id"
            :aria-selected="tab === p.id"
            aria-controls="settings-panel"
            :tabindex="tab === p.id ? 0 : -1"
            :class="{ active: tab === p.id }"
            @click="go(p.id)"
          >
            {{ p.label }}
          </button>
        </div>
        <SettingsPage :title="title" :subtitle="subtitle">
          <!-- ============ Companion ============ -->
          <CompanionPane v-if="tab === 'companion'" />

          <!-- ============ Chat ============ -->
          <ChatPane v-else-if="tab === 'chat'" />

          <template v-else-if="tab === 'automations'">
            <SettingGroup id="programs" title="Command jobs">
              <SettingRow id="approved-programs" label="Approved programs" description="Only these programs may run from a job." tip="Choose an executable from this computer. Scripts use an approved interpreter, with the script file as an argument. Removing a program stops future runs using it.">
                <button :disabled="locked" @click="addAutomationProgram">Add program</button>
                <template #below>
                  <p v-if="!settings.automationsCommands?.length">No programs approved yet.</p>
                  <ul class="approved-programs"><li v-for="program in settings.automationsCommands || []" :key="program"><code>{{ program }}</code><SettingConfirm label="Remove" :disabled="locked" @confirm="saveRow('approved-programs', { automationsCommands: settings.automationsCommands.filter(p => p !== program) })" /></li></ul>
                </template>
              </SettingRow>
              <SettingRow id="command-limits" label="Run limits" description="Two jobs at once, with the newest 200 runs kept for each.">
                <SettingPill>While Castle is open</SettingPill>
              </SettingRow>
            </SettingGroup>
          </template>

          <!-- ============ Rooms ============ -->
          <RoomsPane v-else-if="tab === 'rooms'" part="library" />
          <RoomsPane v-else-if="tab === 'groups'" part="groups" />
          <RoomsPane v-else-if="tab === 'look'" part="look" />
          <RoomsPane v-else-if="tab === 'link'" part="link" />

          <!-- ============ Quick actions ============ -->
          <template v-else-if="tab === 'quick'">
            <SettingGroup id="buttons" title="Your buttons" note="After Save diary, Save project and Save memory">
              <SettingRow v-for="(a, i) in settings.quickActions" :key="a.label + i" :label="a.label">
                <template #description><code>{{ a.command }}</code></template>
                <SettingConfirm label="Remove" :disabled="locked" @confirm="removeAction(i)" />
              </SettingRow>
              <SettingRow v-if="!settings.quickActions?.length" label="No buttons yet" description="Add one below." />
            </SettingGroup>
            <SettingGroup id="add" title="Add a button">
              <SettingRow id="add-label" label="Button name" description="Up to 24 characters.">
                <input v-model="newAction.label" aria-label="Button name" placeholder="Plan my day" maxlength="24" />
              </SettingRow>
              <SettingRow id="add-action" label="Words it types">
                <input v-model="newAction.command" class="wide" aria-label="Words it types" placeholder="the words to type, e.g. plan my day" maxlength="200" @keydown.enter="addAction" />
                <button class="primary" :disabled="locked || !newAction.label.trim() || !newAction.command.trim()" @click="addAction">Add</button>
              </SettingRow>
            </SettingGroup>
          </template>

          <!-- ============ Widgets ============ -->
          <WidgetsView v-else-if="tab === 'widgets'" :theme-id="themeId" :theme-name="themeName" :theme-widgets="themeWidgets" @arrange="emit('arrange')" @changed="widgetsChanged" />

          <!-- ============ Alerts ============ -->
          <AlertsPane v-else-if="tab === 'alerts'" :settings="settings" :busy="locked ? 'busy' : ''" :companion-label="companionLabel" :named-tip="namedTip" @save="(patch, row) => saveRow(row, patch)" @open-room="(room) => emit('open-room', room)" />

          <!-- ============ Sentinel ============ -->
          <SentinelSettings v-else-if="tab === 'sentinel'" :settings="settings" @saved="sentinelChanged" />

          <!-- ============ ComfyUI ============ -->
          <ComfySettings v-else-if="tab === 'comfy'" :settings="settings" @saved="comfyChanged" />

          <!-- ============ Keys ============ -->
          <template v-else-if="tab === 'keys'">
            <KeysPane />
            <VoicePane />
          </template>
          <SettingGroup v-else-if="tab === 'models'" id="models" title="Models" free>
            <ModelsPane />
          </SettingGroup>

          <!-- ============ Database ============ -->
          <template v-else-if="tab === 'database'">
            <SettingGroup id="helpers" title="Helpers" free>
              <HelpersStatus />
            </SettingGroup>
            <SettingGroup id="memory-db" title="Memory database" free>
              <DatabasePanel :companion="settings.companionName ?? 'your companion'" @changed="emit('saved')" />
            </SettingGroup>
            <SettingGroup id="recall-meaning" title="Recall by meaning" free>
              <RecallMeaning />
            </SettingGroup>
            <SettingGroup id="memory-carry" title="What your companion carries" free>
              <MemoryCarry />
            </SettingGroup>
          </template>

          <!-- ============ Backup ============ -->
          <SettingGroup v-else-if="tab === 'backup'" id="backup" title="Backup on GitHub" free>
            <BackupPanel :companion="settings.companionName ?? 'your companion'" />
          </SettingGroup>

          <!-- ============ Environment ============ -->
          <EnvironmentPane v-else-if="tab === 'environment'" />

          <!-- ============ Start-up ============ -->
          <template v-else-if="tab === 'startup'">
            <SettingGroup id="start" title="Start-up">
              <SettingRow id="start-with" :label="words.startWith" :description="view?.startupNote || 'Opens Castle after you sign in. Automations run while Castle stays open, including when hidden or minimized.'">
                <SettingSwitch :model-value="valueOf(settings, 'startWithWindows')" :label="words.startWith" :disabled="locked" @update:model-value="(on) => saveRow('start-with', { startWithWindows: on })" />
              </SettingRow>
              <SettingRow id="wake" :label="`Wake ${companionLabel} on start`" :description="`Starts ${companionLabel}'s session ${words.wakeWhen}.`">
                <SettingSwitch :model-value="valueOf(settings, 'startSessionOnLaunch')" :label="`Wake ${companionLabel} on start`" :disabled="locked" @update:model-value="(on) => saveRow('wake', { startSessionOnLaunch: on })" />
              </SettingRow>
              <SettingRow id="minimise" :label="words.minimise" :description="words.minimiseOff" :tip="words.minimiseHint">
                <SettingSwitch :model-value="valueOf(settings, 'minimizeToTaskbar')" :label="words.minimise" :disabled="locked" @update:model-value="(on) => saveRow('minimise', { minimizeToTaskbar: on })" />
              </SettingRow>
            </SettingGroup>
            <SettingGroup id="clock" title="Clock">
              <SettingRow id="display-clock" label="Show the clock" description="Your local time, top right, before the music controls.">
                <SettingSwitch :model-value="valueOf(settings, 'displayClock')" label="Show the clock" :disabled="locked" @update:model-value="(on) => saveRow('display-clock', { displayClock: on })" />
              </SettingRow>
              <SettingRow id="clock-format" label="Clock format">
                <SettingChoice :model-value="valueOf(settings, 'clockFormat') === '12h' ? '12h' : '24h'" :options="[{ value: '24h', label: '24-hour (14:30)' }, { value: '12h', label: '12-hour (2:30 PM)' }]" label="Clock format" :disabled="locked" @update:model-value="(f) => saveRow('clock-format', { clockFormat: f })" />
              </SettingRow>
            </SettingGroup>
            <!-- WebView2 only (Windows): read once at start, so it says Quit and start again -->
            <SettingGroup v-if="!isMac" id="drawing" title="Drawing">
              <SettingRow id="gpu-compositing" label="Smooth GPU drawing" description="Turn off if the mouse cursor looks frozen inside Castle (seen on some AMD graphics cards). Takes effect after Quit and start again." tip="Quit from the tray icon, then open Castle again: opening it while it is still in the tray only wakes the running copy.">
                <SettingSwitch :model-value="valueOf(settings, 'gpuCompositing')" label="Smooth GPU drawing" :disabled="locked" @update:model-value="(on) => saveRow('gpu-compositing', { gpuCompositing: on })" />
              </SettingRow>
            </SettingGroup>
          </template>

          <!-- ============ About ============ -->
          <template v-else>
            <SettingGroup id="castle" :title="edition.name">
              <SettingRow id="version" :label="`Version ${version}`.trim()" :description="updateLine || 'Castle looks for a new version every few hours.'">
                <button @click="emit('whatsnew')">What's new</button>
                <button @click="emit('guide')">Guide</button>
                <button @click="releasesPage().then(openUrl).catch(() => {})">All releases</button>
              </SettingRow>
              <SettingRow v-if="userType === 'RULER' && edition.public" id="castle-name" label="Your Castle's name" description="As a ruler, name your Castle: the top bar says MEMORYCORE and your name. Empty, it says RULER." tip="Only a ruler can name their Castle. It changes the title in the top bar only - never the program, its folders or anything a member sees of you elsewhere. Letters, digits and spaces, up to 20.">
                <SettingText :model-value="settings.castleName ?? ''" label="Your Castle's name" :maxlength="20" :disabled="locked" @save="saveCastleName" />
              </SettingRow>
              <SettingRow id="update-by-itself" label="Update by itself" :description="`A new version installs on its own only when you have been away from Castle for 10 minutes and nothing is running. A countdown comes first, and Not now stops it. Castle then restarts.`" tip="Off, the top bar offers Update now instead. A copy you built yourself never updates by itself. Your memory, settings and keys stay as they are.">
                <SettingSwitch :model-value="valueOf(settings, 'updateByItself')" label="Update by itself" :disabled="locked" @update:model-value="(on) => saveRow('update-by-itself', { updateByItself: on })" />
              </SettingRow>
              <SettingRow v-if="copiesLine(copies)" id="copies" :label="copies?.leftover || copies?.two ? 'Two copies of Castle' : 'An older Castle'" :description="copiesLine(copies)" tip="An installer run from inside another app can leave a copy of Castle in that app's private folder, and Windows may start that copy. Castle keeps Start with Windows and the Start menu pointing at the real one; the leftover folder can be deleted once Castle opens from the right place." />
              <SettingRow id="licence" label="Licence" description="Free and open source under the MIT license." tip="Change anything - see MAKE-IT-YOURS.md in the source." />
              <SettingRow id="problem-reports" label="Problem reports" :description="problemsLine" tip="A report is the error alone, with folder names, emails, keys and long numbers taken out first. The last 200 stay on this PC either way.">
                <button v-if="edition.public" @click="emit('close'); openReports()">Open</button>
                <SettingSwitch v-else :model-value="valueOf(settings, 'problemReports')" label="Send problem reports to Kiyo" :disabled="locked" @update:model-value="(on) => saveRow('problem-reports', { problemReports: on })" />
              </SettingRow>
              <SettingRow v-if="problems?.recent?.length" id="problems-recent" label="Problems on this PC" :description="`The newest ${Math.min(5, problems.recent.length)} of what Castle met.`">
                <ul class="problem-list">
                  <li v-for="p in problems.recent.slice(0, 5)" :key="`${p.at}-${p.fingerprint}`">
                    <span class="problem-when">{{ problemWhen(p.at) }} · {{ p.place || p.kind }}</span>
                    <span class="problem-words">{{ p.message }}</span>
                  </li>
                </ul>
              </SettingRow>
              <SettingRow id="privacy" label="Your data" description="Your memory, keys and settings stay on this computer." tip="Castle checks GitHub for new versions, and talks to the MemoryCore Foundation only when you sign in or use CHAT. Your memory, keys and settings stay on this computer (and in your private backup, if you choose)." />
            </SettingGroup>
            <SettingGroup id="credits" title="Credits" free>
              <ContributorsWall />
            </SettingGroup>
          </template>
        </SettingsPage>

        <footer>
          <span v-if="busy" class="busy">{{ busy }}</span>
          <span v-else-if="problem" class="warn">{{ problem }}</span>
          <span v-else-if="done" class="good">{{ done }}</span>
        </footer>
      </div>
     </div>
    </div>
  </ModalSheet>
</template>

<style scoped src="./settings/settings-page.css"></style>

<style scoped>.approved-programs{list-style:none;padding:0;display:grid;gap:10px}.approved-programs li{display:flex;align-items:center;gap:16px;justify-content:space-between}.approved-programs code{overflow-wrap:anywhere;min-width:0;font-size:12px}.problem-list{list-style:none;margin:0;padding:0;display:grid;gap:6px;max-width:460px}.problem-list li{display:grid;gap:2px}.problem-when{font-size:11px;color:var(--text-dim)}.problem-words{font-size:12px;overflow-wrap:anywhere}</style>
