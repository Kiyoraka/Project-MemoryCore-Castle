<script setup>
// Settings > Companion > Your own startup: what a new Claude Code session gets (worked out by the
// core from the same functions that start one), and the member's own arguments and variables for
// every session Castle starts. A change is checked by the core as it is typed, and saved only by
// a second press: it changes how every session starts.
import { computed, inject, onMounted, ref, watch } from 'vue'
import SettingGroup from '../../components/settings/SettingGroup.vue'
import SettingRow from '../../components/settings/SettingRow.vue'
import SettingConfirm from '../../components/settings/SettingConfirm.vue'
import { launchCheck, launchPreview } from '../../api/castle.js'
import { SETTINGS_PAGE } from './settingsPage.js'
import { argumentsLine, argumentsText, linesWithoutEquals, modeLine, namesLine, parseArguments, parseVariables, sameLists, variablesText } from './launch.js'

const { settings, locked, saveRow } = inject(SETTINGS_PAGE)

const claude = computed(() => settings.value?.cli === 'claude')
const preview = ref(null)
async function readPreview() {
  preview.value = await launchPreview().catch(() => null)
}

const savedArguments = computed(() => settings.value?.claudeArguments ?? [])
const savedVariables = computed(() => settings.value?.claudeVariables ?? [])
const argumentsDraft = ref('')
const variablesDraft = ref('')
// what the core would keep of each draft, and why it would leave the rest out
const checked = ref({ arguments: [], variables: [], refused: [] })
const checkedFor = ref('')

function resetDrafts() {
  argumentsDraft.value = argumentsText(savedArguments.value)
  variablesDraft.value = variablesText(savedVariables.value)
}

const draftKey = computed(() => `${argumentsDraft.value}\u0000${variablesDraft.value}`)
async function check() {
  const key = draftKey.value
  const answer = await launchCheck(parseArguments(argumentsDraft.value), parseVariables(variablesDraft.value)).catch(() => null)
  // a slower answer for an older draft never stands for the newer one
  if (answer && key === draftKey.value) {
    checked.value = answer
    checkedFor.value = key
  }
}
watch(draftKey, check)

const slips = computed(() => linesWithoutEquals(variablesDraft.value))
const isChecked = computed(() => checkedFor.value === draftKey.value)
const argumentsChanged = computed(() => !sameLists(parseArguments(argumentsDraft.value), savedArguments.value))
const variablesChanged = computed(() => !sameLists(parseVariables(variablesDraft.value), savedVariables.value))
// a draft is saved only whole: nothing refused, and every line a NAME=value
const clean = computed(() => isChecked.value && checked.value.refused.length === 0 && slips.value.length === 0)

async function saveArguments() {
  const saved = await saveRow('claude-arguments', { claudeArguments: checked.value.arguments })
  if (saved) await readPreview()
}
async function saveVariables() {
  const saved = await saveRow('claude-variables', { claudeVariables: checked.value.variables })
  if (saved) await readPreview()
}

onMounted(async () => {
  resetDrafts()
  await Promise.all([readPreview(), check()])
})
// the switches above change the reading too
watch(() => [settings.value?.claudeSkipPermissions, settings.value?.claudeChrome, settings.value?.onlyThisCompanion, settings.value?.cli], readPreview)
</script>

<template>
  <SettingGroup
    id="own-startup"
    title="Your own startup"
    note="Claude Code"
    tip="A session Castle starts does not read your own Claude setup in a DEV tab, and not in HOME either while Only this companion is on. So a flag or a variable you rely on in a terminal reaches those sessions only when it is written here. Everything here takes effect at the next wake; a session already running keeps what it started with."
  >
    <SettingRow id="launch-preview" label="A new session gets" :disabled="!claude" :description="claude ? 'Worked out the same way a session is started.' : 'Only with Claude Code.'">
      <button :disabled="!claude" @click="readPreview">Read again</button>
      <template v-if="claude && preview?.claude" #below>
        <dl class="reading">
          <dt>HOME</dt>
          <dd>{{ modeLine(preview.home) }}</dd>
          <dt>DEV tabs</dt>
          <dd>{{ modeLine(preview.dev) }}</dd>
          <dt>Arguments</dt>
          <dd><code>{{ argumentsLine(preview.dev.arguments) }}</code></dd>
          <dt>Your variables</dt>
          <dd>{{ namesLine(preview.dev.variables) }}</dd>
          <dt>Inherited</dt>
          <dd>{{ namesLine(preview.inherited) }}<span v-if="preview.inherited.length" class="dim"> (set where Castle was started)</span></dd>
        </dl>
      </template>
    </SettingRow>

    <SettingRow
      id="claude-arguments"
      label="Startup arguments"
      :disabled="!claude"
      :description="claude ? 'One per line, handed to Claude Code exactly as written.' : 'Only with Claude Code.'"
      tip="Each line is one argument: an option and its value go on two lines (--add-dir on one, the folder on the next). A line is never split at its spaces and never passes through a shell. They follow the two switches above, in HOME and in every DEV tab. What Castle decides itself cannot be added: which conversation is picked up, the memory it wakes with, whether your personal setup is read."
    >
      <template #below>
        <div class="own">
          <textarea v-model="argumentsDraft" rows="4" spellcheck="false" :disabled="locked || !claude" aria-label="Startup arguments, one per line" placeholder="--add-dir&#10;D:/Projects/shared notes" />
          <div v-if="argumentsChanged" class="own-actions">
            <SettingConfirm v-if="clean" label="Save arguments" sure="Save: every new session starts with these" :disabled="locked" @confirm="saveArguments" />
            <button type="button" @click="argumentsDraft = argumentsText(savedArguments)">Put back</button>
          </div>
        </div>
      </template>
    </SettingRow>

    <SettingRow
      id="claude-variables"
      label="Session variables"
      :disabled="!claude"
      :description="claude ? 'NAME=value, one per line. Kept as plain text, so never a key.' : 'Only with Claude Code.'"
      tip="Environment variables given to every Claude Code session Castle starts, in HOME and in every DEV tab. They are written in Castle's settings file as plain text, so a name that looks like a key (ending _KEY, _TOKEN, _SECRET or _PASSWORD) is refused: keys belong in Settings > Connect > Keys. A variable Castle sets or removes itself cannot be changed from here."
    >
      <template #below>
        <div class="own">
          <textarea v-model="variablesDraft" rows="4" spellcheck="false" :disabled="locked || !claude" aria-label="Session variables, NAME=value, one per line" placeholder="MAX_THINKING_TOKENS=32000" />
          <div v-if="variablesChanged" class="own-actions">
            <SettingConfirm v-if="clean" label="Save variables" sure="Save: every new session starts with these" :disabled="locked" @confirm="saveVariables" />
            <button type="button" @click="variablesDraft = variablesText(savedVariables)">Put back</button>
          </div>
        </div>
      </template>
    </SettingRow>

    <ul v-if="slips.length || (isChecked && checked.refused.length)" class="refused" role="alert">
      <li v-for="line in slips" :key="`slip-${line}`">{{ line }}: write it as NAME=value.</li>
      <li v-for="why in isChecked ? checked.refused : []" :key="why">{{ why }}</li>
      <li class="dim">Take these out to save.</li>
    </ul>
  </SettingGroup>
</template>

<style scoped src="./settings-page.css"></style>
<style scoped>
.reading {
  display: grid;
  grid-template-columns: max-content minmax(0, 1fr);
  gap: 4px 16px;
  margin: 4px 0 0;
  font-size: 12.5px;
}
.reading dt {
  color: var(--text-dim);
}
.reading dd {
  margin: 0;
  overflow-wrap: anywhere;
}
.dim {
  color: var(--text-dim);
}
.own {
  display: grid;
  gap: 6px;
  max-width: 640px;
  margin-top: 4px;
}
.own textarea {
  padding: 8px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.25);
  color: var(--text);
  font-family: ui-monospace, 'Cascadia Mono', Consolas, monospace;
  font-size: 12.5px;
  resize: vertical;
}
.own-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}
.refused {
  margin: 0;
  padding: 8px 16px 12px 32px;
  font-size: 12.5px;
  color: var(--bad);
}
.refused .dim {
  list-style: none;
  margin-left: -16px;
}
</style>
