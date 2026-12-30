<script setup>
// Settings > Keys > Voice: the member's preferred ElevenLabs voice for all of Castle, chosen from the
// voices on their account or written by its ID. The list is asked for when the page opens with a key
// kept, when the key changes, and on Refresh; the key itself never comes here (voices.rs).
import { computed, inject, onBeforeUnmount, ref, watch } from 'vue'
import GlassSelect from '../../components/GlassSelect.vue'
import SettingGroup from '../../components/settings/SettingGroup.vue'
import SettingRow from '../../components/settings/SettingRow.vue'
import SettingText from '../../components/settings/SettingText.vue'
import { voiceSample, voicesList } from '../../api/castle.js'
import { voiceLevel } from '../../components/sound.js'
import { SETTINGS_PAGE } from './settingsPage.js'
import { hasSample, isVoiceId, voiceOptions } from './voicechoice.js'

const { settings, keys, locked, saveRow, rows } = inject(SETTINGS_PAGE)

// the key as the page knows it (masked): a new one means another list
const key = computed(() => keys.value.find((k) => k.name === 'elevenlabs' && k.set)?.masked ?? '')
const chosen = computed(() => settings.value.voiceId || '')
const voices = ref([])
const reading = ref(false)
const refused = ref('')
const options = computed(() => voiceOptions(voices.value, chosen.value))

// only the newest answer counts: the key may change, or the page close, while one is on its way
let round = 0
async function read() {
  const mine = ++round
  refused.value = ''
  reading.value = !!key.value
  if (!key.value) {
    voices.value = []
    return
  }
  try {
    const list = await voicesList()
    if (mine === round) voices.value = list
  } catch (reason) {
    if (mine !== round) return
    voices.value = []
    refused.value = String(reason?.message ?? reason)
  } finally {
    if (mine === round) reading.value = false
  }
}

const line = computed(() => {
  if (!key.value) return 'Needs an ElevenLabs key above.'
  if (reading.value) return 'Reading your voices…'
  return 'Speaks in STUDIO, in your sessions, and in CHAT unless it has its own.'
})

function choose(id) {
  stop()
  return saveRow('preferred-voice', { voiceId: id || null })
}
function write(words) {
  if (!isVoiceId(words)) return rows.failed('preferred-voice-id', 'a voice ID is letters and digits only')
  stop()
  return saveRow('preferred-voice-id', { voiceId: words.trim() || null })
}

// ---------- the chosen voice's sample ----------

const playing = ref(false)
let sound = null
let turn = 0
function stop() {
  turn += 1
  sound?.pause()
  sound = null
  playing.value = false
}
async function play() {
  if (playing.value) return stop()
  stop()
  const mine = turn
  playing.value = true
  rows.clear('preferred-voice')
  try {
    const from = await voiceSample(chosen.value)
    if (mine !== turn) return
    sound = new Audio(from)
    sound.volume = voiceLevel()
    sound.onended = stop
    await sound.play()
  } catch (reason) {
    if (mine !== turn) return
    stop()
    rows.failed('preferred-voice', reason, 'Not played')
  }
}
// another key, or none: its sample stops, and its own voices are read
watch(key, () => {
  stop()
  read()
}, { immediate: true })
onBeforeUnmount(() => {
  round += 1
  stop()
})
</script>

<template>
  <SettingGroup id="preferred-voice-group" title="Voice">
    <SettingRow id="preferred-voice" label="Preferred voice" :disabled="!key" :description="line" tip="The voices on your ElevenLabs account. The sample is ElevenLabs' own ready-made one, so hearing it speaks nothing new. Wake your companion again after a change: a session keeps the voice it started with.">
      <GlassSelect style="width: min(300px, 40vw)" :model-value="chosen" :options="options" :searchable="options.length > 12" :disabled="locked || !key" aria-label="Preferred voice" @update:model-value="choose" />
      <template v-if="key" #below>
        <div class="voice-buttons">
          <button v-if="hasSample(voices, chosen)" type="button" @click="play">{{ playing ? 'Stop' : 'Hear it' }}</button>
          <button type="button" :disabled="reading" @click="read">Refresh the list</button>
        </div>
        <p v-if="refused" class="warn" role="alert">{{ refused }}</p>
      </template>
    </SettingRow>
    <SettingRow id="preferred-voice-id" label="Voice ID" :disabled="!key" :description="key ? 'For a voice that is not in the list. Empty for the default voice.' : 'Needs an ElevenLabs key above.'" tip="Copy a voice's ID from your ElevenLabs Voices page. While this is empty, a dream brain's replies use the CHAT room's voice if you set one there.">
      <SettingText :model-value="chosen" label="Voice ID" placeholder="the default voice" :maxlength="64" :disabled="locked || !key" @save="write" />
    </SettingRow>
  </SettingGroup>
</template>

<style scoped src="./settings-page.css"></style>
<style scoped>
.voice-buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
</style>
