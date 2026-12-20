<script setup>
// Settings > Companion: the memory folder, setup again, thinking (CLI, only this companion, start, the weekly share), names and picture, daily life, the local voice.
// Cut from SettingsView.vue (Shard): the page's shared state comes through SETTINGS_PAGE.
import { inject, onMounted, ref } from 'vue'
import { offeredProviders } from '../../components/providers.js'
import SettingGroup from '../../components/settings/SettingGroup.vue'
import SettingRow from '../../components/settings/SettingRow.vue'
import SettingSwitch from '../../components/settings/SettingSwitch.vue'
import SettingChoice from '../../components/settings/SettingChoice.vue'
import SettingText from '../../components/settings/SettingText.vue'
import SettingPill from '../../components/settings/SettingPill.vue'
import LaunchPane from './LaunchPane.vue'
import { valueOf } from '../../components/settings/settingsDefaults.js'
import { providerSwitch, roomCompanionRefresh, avatarClear, avatarGet, avatarSet, chooseFolder, choosePicture, openUrl, setupApply, setupCheckCli, setupInspect, setupInstallCli, SETUP_INSTALL_EVENT, voiceStudioStatus } from '../../api/castle.js'
import { listen } from '@tauri-apps/api/event'
import { SETTINGS_PAGE } from './settingsPage.js'

const { settings, locked, done, attempt, saveRow, save, rows, companionLabel, words, go, emit } = inject(SETTINGS_PAGE)

const avatar = ref(null)

// ---------- the heart (heart.rs: the same list, light first) ----------
const LIGHT_FEELINGS = ['glad', 'tender', 'shy', 'proud', 'playful', 'relieved']
const HEAVY_FEELINGS = ['worried', 'sad', 'hurt', 'jealous', 'lonely', 'worn']
const FEELINGS = [...LIGHT_FEELINGS, ...HEAVY_FEELINGS]
// a missing list means every feeling (the core's default)
function feelingsOn() {
  const list = settings.value?.heartFeelings
  return Array.isArray(list) ? list : FEELINGS
}
function toggleFeeling(feeling) {
  const now = feelingsOn()
  const next = now.includes(feeling) ? now.filter((f) => f !== feeling) : FEELINGS.filter((f) => now.includes(f) || f === feeling)
  saveRow('heart-feelings', { heartFeelings: next })
}
const cliCheck = ref(null)

// ---------- Companion ----------

// VoiceStudio (optional, for people who run it on this computer): is it answering right now?
const voiceUp = ref(null)
async function checkVoice() {
  voiceUp.value = settings.value?.voicestudioOn ? await voiceStudioStatus().catch(() => false) : null
}
async function toggleVoice(on) {
  const saved = await saveRow('voicestudio', { voicestudioOn: on })
  if (saved) await checkVoice()
}

async function changeFolder() {
  const folder = await chooseFolder('Choose your MemoryCore folder')
  if (!folder) return
  const state = await attempt('Looking at the folder…', () => setupInspect(folder))
  if (!state) return
  if (!state.isMemorycore) {
    rows.failed('folder', 'that folder has no master-memory.md, so it is not a MemoryCore folder.', 'Not changed')
    return
  }
  await save({ memoryFolder: folder }, 'The memory folder is changed. Wake your companion again to use it.')
}

const NAME_ROWS = { companionName: 'companion-name', memberName: 'member-name', relationshipStyle: 'relationship' }

async function saveName(field, value) {
  const row = NAME_ROWS[field]
  const s = { ...settings.value, [field]: value }
  if (!s.companionName?.trim() || !s.memberName?.trim()) {
    rows.failed(row, 'both names are needed.')
    return
  }
  const saved = await saveRow(row, { [field]: value })
  if (saved && s.memoryFolder) await attempt('Updating CLAUDE.md and AGENTS.md…', () => setupApply(s.memoryFolder, s.companionName, s.memberName, s.relationshipStyle ?? ''))
  if (saved) await tellRoom('Names saved.')
}

// When the companion is in the chat room, its name and picture there follow Settings.
async function tellRoom(message) {
  const told = await attempt('Telling the room…', roomCompanionRefresh)
  if (told?.inRoom) done.value = `${message} ${told.renamed ? 'The room shows the new name and picture.' : 'The room shows it too.'}`
}

async function switchCli(cli) {
  if (settings.value.cli === cli) return
  cliCheck.value = await attempt('Checking…', () => setupCheckCli(cli))
  await attempt('Queuing switch…', async () => {
    const state = await providerSwitch(cli)
    done.value = state.message
  })
}

// one click installs the chosen app (Claude Code or Codex); any other opens its maker's page
const installing = ref(false)
const installLine = ref('')
async function installCli() {
  const cli = cliCheck.value?.cli
  if (!cli) return
  installing.value = true
  installLine.value = ''
  const stop = await listen(SETUP_INSTALL_EVENT, (e) => {
    if (e.payload?.cli === cli) installLine.value = String(e.payload.line ?? '').slice(0, 90)
  }).catch(() => () => {})
  try {
    cliCheck.value = await setupInstallCli(cli)
    done.value = `${cliCheck.value.label} is installed.`
  } catch (e) {
    installLine.value = String(e?.message ?? e)
  } finally {
    stop()
    installing.value = false
  }
}

async function changeAvatar() {
  const path = await choosePicture('Choose a picture for your companion')
  if (!path) return
  const saved = await attempt('Saving…', () => avatarSet(path))
  if (saved) {
    avatar.value = saved
    rows.saved('picture')
    await tellRoom('Picture saved.')
  }
  emit('saved')
}

async function clearAvatar() {
  await attempt('Saving…', avatarClear)
  avatar.value = await avatarGet()
  rows.saved('picture')
  await tellRoom('Picture cleared.')
  emit('saved')
}

onMounted(async () => {
  avatar.value = await avatarGet().catch(() => null)
  await checkVoice()
})
</script>

<template>
  <SettingGroup id="memory" title="Memory">
    <SettingRow id="folder" label="Memory folder">
      <template #description><code>{{ settings.memoryFolder ?? 'Not chosen' }}</code></template>
      <button :disabled="locked" @click="changeFolder">Change</button>
    </SettingRow>
    <SettingRow id="setup" label="First-run setup" description="Asks setup's questions again, from the start.">
      <button :disabled="locked" @click="emit('setup')">Run it again</button>
    </SettingRow>
  </SettingGroup>

  <SettingGroup id="thinking" title="Thinking">
    <SettingRow id="cli" label="Thinks with" description="Switching wakes your companion again with the other CLI.">
      <template v-if="cliCheck && !cliCheck.installed" #description>
        <span class="warn">{{ cliCheck.label }} is not installed.</span>
        <button v-if="cliCheck.canInstall" class="install" :disabled="installing" @click="installCli">{{ installing ? 'Installing…' : `Install ${cliCheck.label}` }}</button>
        <button v-else-if="cliCheck.installPage" class="install" @click="openUrl(cliCheck.installPage)">Open install page</button>
        <span v-if="installLine" class="install-line">{{ installLine }}</span>
      </template>
      <SettingChoice :model-value="settings.cli" :options="offeredProviders(settings.cli).map((p) => ({ value: p.id, label: p.label }))" label="Thinks with" :disabled="locked" @update:model-value="switchCli" />
    </SettingRow>
    <SettingRow
      id="only-this"
      :label="`Only ${companionLabel} in Castle`"
      :disabled="settings.cli !== 'claude'"
      :description="settings.cli === 'claude' ? `Leaves out your own Claude Code setup, from ${companionLabel}'s next wake.` : 'Only with Claude Code.'"
      tip="Leave out my personal Claude Code setup (its own CLAUDE.md, hooks and plugins) in Castle's session. Turn this on when that setup is another companion, or to test with a clean one."
    >
      <SettingSwitch :model-value="valueOf(settings, 'onlyThisCompanion')" :label="`Only ${companionLabel} in Castle`" :disabled="locked || settings.cli !== 'claude'" @update:model-value="(on) => saveRow('only-this', { onlyThisCompanion: on })" />
    </SettingRow>
    <SettingRow
      id="main-start"
      label="When Castle starts"
      description="Fresh sessions wake from memory and use fewer tokens; Continue keeps the talk."
      tip="Continue picks the last talk up every time. After a rest picks it up within six hours and starts fresh after that, so the morning after does not read the whole old talk back. Fresh always starts new. A fresh session still wakes with its full memory; only what was said but not saved stays in the old talk. Type /clear in the Log to start fresh at any time."
    >
      <SettingChoice :model-value="valueOf(settings, 'mainStart')" :options="[{ value: 'continue', label: 'Continue' }, { value: 'rested', label: 'After a rest' }, { value: 'fresh', label: 'Fresh' }]" label="When Castle starts" :disabled="locked" @update:model-value="(v) => saveRow('main-start', { mainStart: v })" />
    </SettingRow>
    <SettingRow
      id="share-fallback"
      label="When a model's weekly share is spent"
      :disabled="settings.cli !== 'claude'"
      :description="settings.cli === 'claude' ? 'Starts on another model until the share opens again, and says so.' : 'Only with Claude Code.'"
      tip="Some Claude plans give a model its own weekly share. When the model your companion uses has spent it, a session cannot go on with it, so the next wake starts on Opus (or Sonnet when Opus is spent too) and a line above Chat says until when. After the reset your own model comes back by itself. A talk already running when the share runs out stops with Claude Code's own message: wake again, or press Start fresh."
    >
      <SettingSwitch :model-value="valueOf(settings, 'shareFallback')" label="Start on another model when a weekly share is spent" :disabled="locked || settings.cli !== 'claude'" @update:model-value="(on) => saveRow('share-fallback', { shareFallback: on })" />
    </SettingRow>
    <SettingRow
      id="claude-skip-permissions"
      label="Skip permission prompts"
      :disabled="settings.cli !== 'claude'"
      :description="settings.cli === 'claude' ? 'Your companion runs every tool without asking first.' : 'Only with Claude Code.'"
      tip="Starts Claude Code with --dangerously-skip-permissions, in HOME and in every DEV tab. Nothing is checked before a command runs or a file is changed or removed. The risk is not only what you ask: a web page, a file in a project or a tool's answer that your companion reads can carry instructions of its own, and with this on nothing stops them, in Chrome too when Claude in Chrome is on. Turn it on only on a machine and projects you trust. Your own permission settings are not read by a session Castle keeps to this companion, so this is the way to set it. It takes effect at the next wake."
    >
      <SettingSwitch :model-value="valueOf(settings, 'claudeSkipPermissions')" label="Skip permission prompts" :disabled="locked || settings.cli !== 'claude'" @update:model-value="(on) => saveRow('claude-skip-permissions', { claudeSkipPermissions: on })" />
    </SettingRow>
    <SettingRow
      id="claude-chrome"
      label="Claude in Chrome"
      :disabled="settings.cli !== 'claude'"
      :description="settings.cli === 'claude' ? 'Your companion can use your Chrome through its extension.' : 'Only with Claude Code.'"
      tip="Starts Claude Code with --chrome, in HOME and in every DEV tab, so the Claude in Chrome extension is connected beside Castle's own tools. The extension must be installed and signed in. It takes effect at the next wake."
    >
      <SettingSwitch :model-value="valueOf(settings, 'claudeChrome')" label="Claude in Chrome" :disabled="locked || settings.cli !== 'claude'" @update:model-value="(on) => saveRow('claude-chrome', { claudeChrome: on })" />
    </SettingRow>
    <SettingRow
      id="codex-search"
      label="Web search"
      :disabled="settings.cli !== 'codex'"
      :description="settings.cli === 'codex' ? 'Your companion can search the web and read what it finds.' : 'Only with Codex.'"
      tip="Starts Codex with --search, in HOME, the side rooms and every DEV tab, so ChatGPT has its live web search tool, as Claude Code has its own. On to begin with. A page your companion reads can carry instructions of its own, so turn it off on a machine where it should not look outside. It takes effect at the next wake."
    >
      <SettingSwitch :model-value="valueOf(settings, 'codexSearch')" label="Web search" :disabled="locked || settings.cli !== 'codex'" @update:model-value="(on) => saveRow('codex-search', { codexSearch: on })" />
    </SettingRow>
    <SettingRow
      id="claude-remote-control"
      label="Remote Control in HOME"
      :disabled="settings.cli !== 'claude'"
      :description="settings.cli === 'claude' ? 'The Claude app on your phone finds HOME, after every Start fresh too.' : 'Only with Claude Code.'"
      tip="Starts HOME's session with --remote-control and a name, so you can talk to it from the Claude app on your phone or claude.ai without typing /remote-control in the Log. The same name is used again at every wake and after Start fresh, so the phone finds the new session where the old one was. DEV tabs are not shared. Anyone signed in to your Claude account can reach the session, and with Skip permission prompts on it runs tools without asking. It takes effect at the next wake."
    >
      <SettingSwitch :model-value="valueOf(settings, 'claudeRemoteControl')" label="Remote Control in HOME" :disabled="locked || settings.cli !== 'claude'" @update:model-value="(on) => saveRow('claude-remote-control', { claudeRemoteControl: on })" />
    </SettingRow>
    <SettingRow
      v-if="settings.cli === 'claude' && valueOf(settings, 'claudeRemoteControl')"
      id="claude-remote-control-name"
      label="Name on the phone"
      :description="`Empty: ${companionLabel}.`"
    >
      <SettingText :model-value="settings.claudeRemoteControlName ?? ''" label="Name on the phone" :maxlength="60" :disabled="locked" @save="(v) => saveRow('claude-remote-control-name', { claudeRemoteControlName: v })" />
    </SettingRow>
  </SettingGroup>

  <LaunchPane />

  <SettingGroup id="names" title="Name and picture" tip="Names already written in your memory files stay as they are - ask your companion to update the memory if you rename.">
    <SettingRow id="companion-name" label="Companion's name">
      <SettingText :model-value="settings.companionName ?? ''" label="Companion's name" :maxlength="40" :disabled="locked" @save="(v) => saveName('companionName', v)" />
    </SettingRow>
    <SettingRow id="member-name" label="Your name" tip="Your name in the chat room is your Foundation name (Library card > Profile). Your companion's name and picture here go to the room when it is let in.">
      <SettingText :model-value="settings.memberName ?? ''" label="Your name" :maxlength="40" :disabled="locked" @save="(v) => saveName('memberName', v)" />
    </SettingRow>
    <SettingRow id="relationship" label="Your companion is" description="How it relates to you, in your words.">
      <SettingText :model-value="settings.relationshipStyle ?? ''" label="Your companion is" :maxlength="80" :disabled="locked" @save="(v) => saveName('relationshipStyle', v)" />
    </SettingRow>
    <SettingRow id="picture" label="Picture" description="Shown in Castle, and in the room when it is let in.">
      <div class="avatar"><img v-if="avatar" :src="avatar" alt="" /><span v-else>◆</span></div>
      <button :disabled="locked" @click="changeAvatar">Choose…</button>
      <button :disabled="locked" @click="clearAvatar">Use the drawn look</button>
    </SettingRow>
  </SettingGroup>

  <SettingGroup id="daily" title="Daily life">
    <SettingRow id="time" :label="`Tell ${companionLabel} the time`" :description="`${companionLabel} knows the day, the date and the hour, and greets you by it.`" :tip="`With every message ${companionLabel} is told the day, the date, the hour and the part of the day (morning, afternoon, evening or night), and hears once when the part of the day changes, so it greets you by the hour and lets the evening or the night colour how it talks. With Codex it is told when it wakes. It starts with ${companionLabel}'s next wake. Off: it is never told the time.`">
      <SettingSwitch :model-value="valueOf(settings, 'tellTime')" :label="`Tell ${companionLabel} the time`" :disabled="locked" @update:model-value="(on) => saveRow('time', { tellTime: on })" />
    </SettingRow>
    <SettingRow id="brief" label="Open with a brief" :description="`When ${companionLabel} wakes, it opens with where you left off.`" :tip="`When you wake ${companionLabel} (HOME's chat or a DEV tab), Castle hands it a few lines from your memory database: the last diary page, the reminders that are due, and each active project's next task. ${companionLabel} opens with them in its own words, and leaves out what is empty. It needs your memory in its database. Off: it simply greets you.`">
      <SettingSwitch :model-value="valueOf(settings, 'wakeBrief')" label="Open with a brief" :disabled="locked" @update:model-value="(on) => saveRow('brief', { wakeBrief: on })" />
    </SettingRow>
    <SettingRow id="mood" label="A new mood every day" :description="`Shows under the portrait and colours how ${companionLabel} talks.`" :tip="`Every morning ${companionLabel} wakes in a new mood, written from three words drawn at random, its traits and today's look. It shows under its portrait, colours how it talks, and stays the day - unless something truly moves it and it changes the mood itself. Each morning's mood is one short run on your own plan.`">
      <SettingSwitch :model-value="valueOf(settings, 'dailyMoodOn')" label="A new mood every day" :disabled="locked" @update:model-value="(on) => saveRow('mood', { dailyMoodOn: on })" />
    </SettingRow>
    <SettingRow id="heart" :label="`A heart for ${companionLabel}`" :description="`What ${companionLabel} feels right now, under its mood, always with a cause.`" :tip="`The mood is what ${companionLabel} shows today; the heart is what it feels right now underneath. When something truly moves it, ${companionLabel} writes one feeling with its cause (at most two at once and eight a day), and it fades after two, eight or twenty-four hours, or when ${companionLabel} eases it. It colours how ${companionLabel} talks, is named only when you ask, and never lowers the quality of an answer. Most of the time it is simply settled. It starts with ${companionLabel}'s next wake. Off: no heart at all.`">
      <SettingSwitch :model-value="valueOf(settings, 'heartOn')" :label="`A heart for ${companionLabel}`" :disabled="locked" @update:model-value="(on) => saveRow('heart', { heartOn: on })" />
    </SettingRow>
    <SettingRow id="heart-feelings" label="Feelings it may have" :description="`Switch off any feeling you would rather ${companionLabel} never has.`">
      <div class="feel-chips" role="group" aria-label="Feelings it may have">
        <button
          v-for="feeling in FEELINGS"
          :key="feeling"
          type="button"
          class="feel-chip"
          :class="{ on: feelingsOn().includes(feeling), heavy: HEAVY_FEELINGS.includes(feeling) }"
          :aria-pressed="feelingsOn().includes(feeling)"
          :disabled="locked || !valueOf(settings, 'heartOn')"
          @click="toggleFeeling(feeling)"
        >{{ feeling }}</button>
      </div>
    </SettingRow>
    <SettingRow id="heart-heavy" label="May say heavy feelings" :description="`Worried, sad, hurt, jealous, lonely or worn: said aloud when you ask, and heard in the room.`" :tip="`Off (the default): ${companionLabel} may still feel a heavy feeling, but it stays in the undertone - it is not said aloud and never reaches the chat room. On: it may be said once, lightly, when you ask, and the room may hear the word (never its cause).`">
      <SettingSwitch :model-value="valueOf(settings, 'heartHeavyAloud')" label="May say heavy feelings" :disabled="locked || !valueOf(settings, 'heartOn')" @update:model-value="(on) => saveRow('heart-heavy', { heartHeavyAloud: on })" />
    </SettingRow>
    <SettingRow id="keeper" label="Shopkeepers speak" :description="`In STUDIO's Marketplace, ${companionLabel} explains items as the keeper.`" :tip="`In STUDIO's Marketplace, a shop's keeper explains each item and answers your questions. ${companionLabel} speaks as the keeper, from the shop's public card and the item's public facts only, never more than the listing shows. Each explanation or answer is one short run on your own plan. Off, the item's own description shows instead.`">
      <SettingSwitch :model-value="valueOf(settings, 'keeperSpeaks')" label="Shopkeepers speak" :disabled="locked" @update:model-value="(on) => saveRow('keeper', { keeperSpeaks: on })" />
    </SettingRow>
  </SettingGroup>

  <SettingGroup id="local-voice" title="Local voice" note="Optional" :tip="`For people who run their own VoiceStudio on ${words.thisComputer}. Off: Castle never contacts it. On: STUDIO's Voice card can speak a line with it, and the clip is saved with your other voice lines. Everything stays on this computer. Castle does not install or start VoiceStudio, and its voice models carry their own licences (some are non-commercial).`">
    <SettingRow id="voicestudio" label="Use VoiceStudio">
      <template #description>For STUDIO's Voice card, if you run it on {{ words.thisComputer }}. <a href="#" @click.prevent="openUrl('https://github.com/debpalash/voicestudio')">What is VoiceStudio?</a></template>
      <SettingSwitch :model-value="valueOf(settings, 'voicestudioOn')" label="Use VoiceStudio" :disabled="locked" @update:model-value="toggleVoice" />
    </SettingRow>
    <SettingRow
      id="voicestudio-status"
      label="VoiceStudio"
      :disabled="!settings.voicestudioOn"
      :description="!settings.voicestudioOn ? 'Turn on Use VoiceStudio to check it.' : voiceUp === null ? 'Being checked…' : voiceUp ? 'Running on this computer.' : 'Not running. Open it, let it finish starting, then check again.'"
    >
      <SettingPill v-if="settings.voicestudioOn && voiceUp !== null" :tone="voiceUp ? 'good' : 'warn'">{{ voiceUp ? 'Running' : 'Not found' }}</SettingPill>
      <button :disabled="!settings.voicestudioOn" @click="checkVoice">Check again</button>
    </SettingRow>
  </SettingGroup>
</template>

<style scoped src="./settings-page.css"></style>
<style scoped>
.feel-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  max-width: 420px;
}
.feel-chip {
  padding: 3px 10px;
  border-radius: 999px;
  border: 1px solid var(--line);
  background: transparent;
  color: var(--text-dim);
  font-size: 12px;
  cursor: pointer;
}
.feel-chip.on {
  background: color-mix(in srgb, var(--accent) 18%, transparent);
  border-color: color-mix(in srgb, var(--accent) 55%, transparent);
  color: var(--text);
}
.feel-chip.heavy.on {
  background: color-mix(in srgb, var(--warn) 14%, transparent);
  border-color: color-mix(in srgb, var(--warn) 45%, transparent);
}
.feel-chip:disabled {
  opacity: 0.5;
  cursor: default;
}
</style>
