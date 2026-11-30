<script setup>
// Settings > Database > Recall by meaning (Castle Echo): the member chooses a model, its size said on
// the button before anything downloads; then the diary is read once. The model runs on this computer
// and no diary line ever leaves it. Remove takes the files and the index away; recall finds by words.
import { onBeforeUnmount, onMounted, ref } from 'vue'
import SettingRow from './settings/SettingRow.vue'
import SettingConfirm from './settings/SettingConfirm.vue'
import { onRecallDownload, onRecallIndex, recallMeaningInstall, recallMeaningRebuild, recallMeaningRemove, recallMeaningStatus } from '../api/castle.js'
import { MODEL_CHOICES, progressLine, sizeOf } from './recallmeaning.js'

const status = ref(null)
const busy = ref('')
const progress = ref('')
const problem = ref('')
const done = ref('')
let stops = []

async function read() {
  status.value = await recallMeaningStatus().catch(() => null)
}
async function choose(model) {
  problem.value = ''
  done.value = ''
  busy.value = model
  progress.value = progressLine('download', 0, 1)
  try {
    const r = await recallMeaningInstall(model)
    done.value = `Read ${r.chunks.toLocaleString('en-US')} pieces of your diary.`
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = ''
    progress.value = ''
    await read()
  }
}
async function rebuild() {
  problem.value = ''
  busy.value = 'rebuild'
  try {
    const r = await recallMeaningRebuild()
    done.value = `Up to date: ${r.chunks.toLocaleString('en-US')} pieces, ${r.embedded.toLocaleString('en-US')} newly read.`
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = ''
    progress.value = ''
    await read()
  }
}
async function remove() {
  problem.value = ''
  busy.value = 'remove'
  try {
    status.value = await recallMeaningRemove()
    done.value = 'Removed. Recall finds by words again.'
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = ''
  }
}
const modelOf = (name) => status.value?.models?.find((m) => m.name === name)

onMounted(async () => {
  await read()
  stops = [await onRecallDownload((p) => (progress.value = progressLine('download', p.done, p.total))), await onRecallIndex((p) => (progress.value = progressLine('index', p.done, p.total)))]
})
onBeforeUnmount(() => stops.forEach((stop) => stop?.()))
</script>

<template>
  <div class="recall-meaning">
    <p class="hint">Your companion finds memories by what they mean, not only the exact words. The model runs on this computer; no diary line ever leaves it.</p>
    <p v-if="status && !status.supported" class="hint">Recall by meaning runs on Windows and macOS. Recall still finds by words.</p>
    <template v-else-if="status">
      <SettingRow v-for="m in MODEL_CHOICES" :id="`recall-${m.name}`" :key="m.name" :label="m.label" :description="m.line" :tip="m.tip">
        <span v-if="status.active === m.name" class="pill">In use</span>
        <button v-else type="button" class="primary" :disabled="!!busy" @click="choose(m.name)">
          {{ busy === m.name ? 'Working…' : modelOf(m.name)?.downloadBytes ? `Use it (${sizeOf(modelOf(m.name).downloadBytes)})` : 'Use it' }}
        </button>
      </SettingRow>
      <p v-if="progress" class="hint" role="status">{{ progress }}</p>
      <SettingRow v-if="status.active" id="recall-index" label="Your diary, read" :description="status.pieces != null ? `${status.pieces.toLocaleString('en-US')} pieces, ${(status.vectors ?? 0).toLocaleString('en-US')} read by the model` : 'Needs the memory database (above).'">
        <button type="button" :disabled="!!busy" @click="rebuild">{{ busy === 'rebuild' ? 'Reading…' : 'Read again' }}</button>
      </SettingRow>
      <SettingRow v-if="status.active || status.models.some((m) => m.here)" id="recall-remove" label="Remove the model" description="Deletes the model files and what was read. Recall finds by words again.">
        <SettingConfirm label="Remove" sure="Yes, remove" :disabled="!!busy" @confirm="remove" />
      </SettingRow>
      <p v-if="done" class="hint" role="status">{{ done }}</p>
      <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
      <p class="hint small">Models: multilingual-e5-small (MIT, intfloat) and bge-m3 (MIT, BAAI), from Hugging Face; ONNX Runtime (MIT, Microsoft).</p>
    </template>
  </div>
</template>

<style scoped>
.recall-meaning {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.hint {
  margin: 0;
  font-size: 13px;
  opacity: 0.85;
}
.hint.small {
  font-size: 12px;
  opacity: 0.65;
}
.problem {
  margin: 0;
  font-size: 13px;
  color: #ffb4b4;
}
.pill {
  padding: 3px 10px;
  border-radius: 999px;
  border: 1px solid var(--line, rgba(200, 180, 255, 0.38));
  font-size: 12px;
}
</style>
