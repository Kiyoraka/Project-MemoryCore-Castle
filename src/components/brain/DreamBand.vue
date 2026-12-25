<script setup>
// DIARY: the dream diaries of the day on show, in a band of their own under the companion's own page, so they are
// never read as its words. Nothing at all for a day no brain wrote about, or a member who never opened BRAIN.
import { ref, watch } from 'vue'
import MarkdownText from '../MarkdownText.vue'
import { brainDreams } from '../../api/castle.js'

const props = defineProps({ day: { type: String, default: '' }, companion: { type: String, default: '' } })
const pages = ref([])
let asked = 0
watch(() => props.day, async (day) => {
  const mine = ++asked
  pages.value = []
  if (!/^\d{4}-\d{2}-\d{2}$/.test(day ?? '')) return
  try {
    const answer = await brainDreams(day)
    if (mine === asked) pages.value = answer ?? []
  } catch {
    // the diary itself is unchanged
  }
}, { immediate: true })
</script>

<template>
  <aside v-if="pages.length" class="dreams" :aria-label="`While ${companion || 'your companion'} slept`">
    <h2>While {{ companion || 'your companion' }} slept</h2>
    <article v-for="p in pages" :key="p.label">
      <h3>{{ p.label }}'s dream diary</h3>
      <MarkdownText :text="p.entry.entry" size="chat" />
    </article>
  </aside>
</template>

<style scoped>
.dreams { max-width: 720px; margin: 22px auto 0; padding: 14px 18px; border: 1px dashed color-mix(in srgb, var(--accent) 45%, var(--line)); border-radius: 14px; background: color-mix(in srgb, var(--accent) 6%, transparent); }
h2 { margin: 0 0 8px; color: var(--accent); font-size: 12px; font-weight: 600; letter-spacing: 0.1em; text-transform: uppercase; }
h3 { margin: 8px 0 4px; font-size: 13px; font-weight: 600; }
</style>
