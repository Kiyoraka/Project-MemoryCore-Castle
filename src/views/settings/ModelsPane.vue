<script setup>
// Settings > You > Models (S-1129-8, his design A): a tab per CLI; each kind of session Castle starts
// has a model and an effort, saved at once; the CATALOG on the right says what each model is for.
// The member's own Claude list is fetched with Refresh; the aliases show when it cannot be.
import { computed, onMounted, ref, watch } from 'vue'
import GlassSelect from '../../components/GlassSelect.vue'
import { getSettings, modelSeatSet, modelTab } from '../../api/castle.js'
import { CLI_TABS, EFFORT_WORDS, dots, firstTab, listLine, modelOptions } from './models.js'

const active = ref('claude')
const tabs = ref({}) // cli -> Tab (model_seats.rs)
const busy = ref(false)
const saved = ref('')
const problem = ref('')
const tab = computed(() => tabs.value[active.value] ?? null)

async function load(cli, refresh = false) {
  busy.value = true
  problem.value = ''
  try {
    tabs.value = { ...tabs.value, [cli]: await modelTab(cli, refresh) }
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = false
  }
}
async function set(seat, patch) {
  const choice = { ...seat.choice, ...patch }
  problem.value = ''
  try {
    seat.choice = await modelSeatSet(active.value, seat.id, choice.model ?? null, choice.effort ?? null)
    saved.value = seat.id
    setTimeout(() => (saved.value === seat.id ? (saved.value = '') : null), 1500)
  } catch (reason) {
    problem.value = String(reason)
  }
}
watch(active, (cli) => {
  if (!tabs.value[cli]) load(cli)
})
onMounted(async () => {
  const settings = (await getSettings().catch(() => null))?.settings
  active.value = firstTab(settings?.cli)
  await load(active.value)
})
</script>

<template>
  <div class="models-pane">
    <div class="models-head">
      <div class="models-tabs" role="tablist" aria-label="Which CLI">
        <button v-for="t in CLI_TABS" :key="t.id" role="tab" :aria-selected="active === t.id" :class="{ on: active === t.id }" @click="active = t.id">{{ t.label }}</button>
      </div>
      <span class="models-line">{{ listLine(tab) }}</span>
      <button v-if="active === 'claude'" type="button" :disabled="busy" @click="load('claude', true)">{{ busy ? 'Fetching…' : 'Refresh' }}</button>
    </div>
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>

    <div v-if="tab" class="models-body">
      <div class="seats">
        <div v-for="seat in tab.seats" :id="`model-${seat.id}`" :key="seat.id" class="seat">
          <div class="seat-top">
            <span class="seat-name">{{ seat.label }}</span>
            <span v-if="saved === seat.id" class="saved">Saved ✓</span>
            <GlassSelect v-if="!tab.fixed" class="seat-model" :model-value="seat.choice.model" :options="modelOptions(tab.models, seat.choice.model)" placeholder="The CLI's default" @update:model-value="(v) => set(seat, { model: v })" />
            <span v-else class="seat-fixed">Its own default</span>
          </div>
          <div v-if="tab.efforts.length" class="efforts" role="group" :aria-label="`${seat.label} effort`">
            <button v-for="e in tab.efforts" :key="e" type="button" :class="{ on: seat.choice.effort === e }" :aria-pressed="seat.choice.effort === e" @click="set(seat, { effort: e })">{{ EFFORT_WORDS[e] ?? e }}</button>
          </div>
        </div>
      </div>
      <aside v-if="tab.models.length" class="catalog" aria-label="Catalog">
        <h4>Catalog</h4>
        <div v-for="m in tab.models" :key="m.id" class="model-card">
          <div class="model-top">
            <span class="model-name">{{ m.name }}</span>
            <span class="model-help" :title="m.note" :aria-label="m.note" tabindex="0">?</span>
          </div>
          <div class="dots" :aria-label="`${m.rank} of 5`"><span v-for="(lit, i) in dots(m.rank)" :key="i" :class="{ lit }"></span></div>
        </div>
        <p class="catalog-note">Castle's own guide, not a benchmark.</p>
      </aside>
    </div>
  </div>
</template>

<style scoped>
.models-pane {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.models-head {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}
.models-tabs {
  display: flex;
  gap: 4px;
}
.models-tabs button.on {
  font-weight: 650;
  border-color: var(--accent, #b48cff);
}
.models-line {
  flex: 1;
  font-size: 12px;
  opacity: 0.75;
}
.models-body {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 260px;
  gap: 16px;
  align-items: start;
}
.seats {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.seat {
  padding: 12px 14px;
  border: 1px solid var(--line, rgba(200, 180, 255, 0.3));
  border-radius: 12px;
}
.seat-top {
  display: flex;
  align-items: center;
  gap: 10px;
}
.seat-name {
  flex: 1;
  font-weight: 600;
}
.seat-model {
  min-width: 180px;
}
.seat-fixed,
.saved {
  font-size: 12px;
  opacity: 0.75;
}
.efforts {
  display: flex;
  gap: 6px;
  margin-top: 8px;
}
.efforts button {
  padding: 3px 10px;
  border-radius: 999px;
  font-size: 12px;
}
.efforts button.on {
  background: var(--accent, #b48cff);
  color: #fff;
}
.catalog {
  padding: 12px;
  border: 1px solid var(--line, rgba(200, 180, 255, 0.3));
  border-radius: 12px;
}
.catalog h4 {
  margin: 0 0 8px;
  font-size: 12px;
  letter-spacing: 0.16em;
  text-transform: uppercase;
}
.model-card {
  padding: 8px 10px;
  margin-bottom: 8px;
  border: 1px solid var(--line, rgba(200, 180, 255, 0.25));
  border-radius: 10px;
}
.model-top {
  display: flex;
  justify-content: space-between;
}
.model-name {
  font-weight: 600;
}
.model-help {
  width: 20px;
  height: 20px;
  border: 1px solid currentColor;
  border-radius: 50%;
  font-size: 11px;
  text-align: center;
  line-height: 18px;
  cursor: help;
}
.dots {
  display: flex;
  gap: 4px;
  margin-top: 6px;
}
.dots span {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.15);
}
.dots span.lit {
  background: var(--accent, #b48cff);
}
.catalog-note,
.problem {
  margin: 4px 0 0;
  font-size: 11px;
  opacity: 0.6;
}
.problem {
  color: #ffb4b4;
  opacity: 1;
}
</style>
