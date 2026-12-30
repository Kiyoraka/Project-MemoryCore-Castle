<script setup>
// Settings > Keys > Video: the Seedance version the companion's clips are made with, chosen from what the
// member's BytePlus key can see. The list is asked for when the page opens with a key kept, when the key
// changes, and on Refresh; the key itself never comes here (video_models.rs).
import { computed, inject, onBeforeUnmount, ref, watch } from 'vue'
import GlassSelect from '../../components/GlassSelect.vue'
import SettingGroup from '../../components/settings/SettingGroup.vue'
import SettingRow from '../../components/settings/SettingRow.vue'
import { videoModels } from '../../api/castle.js'
import { SETTINGS_PAGE } from './settingsPage.js'
import { videoOptions } from './videochoice.js'

const { settings, keys, locked, saveRow } = inject(SETTINGS_PAGE)

// the key as the page knows it (masked): a new one means another list
const key = computed(() => keys.value.find((k) => k.name === 'seedance' && k.set)?.masked ?? '')
const chosen = computed(() => settings.value.videoModel || '')
const models = ref([])
const reading = ref(false)
const refused = ref('')
const options = computed(() => videoOptions(models.value, chosen.value))

// only the newest answer counts: the key may change, or the page close, while one is on its way
let round = 0
async function read() {
  const mine = ++round
  refused.value = ''
  reading.value = !!key.value
  if (!key.value) {
    models.value = []
    return
  }
  try {
    const list = await videoModels()
    if (mine !== round) return
    models.value = list
    if (!list.length) refused.value = 'This key sees no Seedance version yet. Activate one in the BytePlus ModelArk console.'
  } catch (reason) {
    if (mine !== round) return
    models.value = []
    refused.value = String(reason?.message ?? reason)
  } finally {
    if (mine === round) reading.value = false
  }
}

const line = computed(() => {
  if (!key.value) return 'Needs a Seedance key above.'
  if (reading.value) return 'Reading what your key can use…'
  return 'Makes the clips your companion renders. Newer versions can cost more.'
})

const choose = (id) => saveRow('video-model', { videoModel: id || null })

watch(key, read, { immediate: true })
onBeforeUnmount(() => (round += 1))
</script>

<template>
  <SettingGroup id="video-model-group" title="Video">
    <SettingRow id="video-model" label="Seedance version" :disabled="!key" :description="line" tip="The versions your BytePlus key can see. BytePlus may still ask you to activate one in its ModelArk console before the first clip. Wake your companion again after a change: a session keeps the version it started with.">
      <GlassSelect style="width: 240px; max-width: 100%" :model-value="chosen" :options="options" :disabled="locked || !key" aria-label="Seedance version" @update:model-value="choose" />
      <template v-if="key" #below>
        <div class="video-buttons">
          <button type="button" :disabled="reading" @click="read">Refresh the list</button>
        </div>
        <p v-if="refused" class="warn" role="alert">{{ refused }}</p>
      </template>
    </SettingRow>
  </SettingGroup>
</template>

<style scoped src="./settings-page.css"></style>
<style scoped>
.video-buttons {
  display: flex;
}
</style>
