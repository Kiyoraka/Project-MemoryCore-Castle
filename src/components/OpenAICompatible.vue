<script setup>
// A small chat over any OpenAI-compatible endpoint. Base URL and model are kept
// in Castle's settings; the key comes from the already-saved OpenAI key (or none
// for a local server). This is a separate way to talk to a model - the companion's
// own memory session still runs through Claude Code / Codex / Gemini / Grok.
import { ref } from 'vue'
import { openaiChat } from '../api/castle.js'

const props = defineProps({
  base: { type: String, default: 'http://localhost:11434' },
  model: { type: String, default: 'llama3.2' },
})
const emit = defineEmits(['close'])

const draft = ref('')
const busy = ref(false)
const problem = ref('')
const replies = ref([])

async function send() {
  const text = draft.value.trim()
  if (!text || busy.value) return
  draft.value = ''
  problem.value = ''
  replies.value.push({ role: 'user', content: text })
  busy.value = true
  try {
    const answer = await openaiChat(replies.value, props.base, props.model)
    replies.value.push({ role: 'assistant', content: answer })
  } catch (e) {
    problem.value = String(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="openai-compat">
    <header>
      <strong>OpenAI-compatible chat</strong>
      <span class="hint">{{ base }} · {{ model }}</span>
      <button aria-label="Close" @click="emit('close')">×</button>
    </header>
    <div class="log" aria-live="polite">
      <p v-if="!replies.length" class="empty">Ask anything. Works with Ollama, LM Studio, vLLM or OpenAI.</p>
      <div v-for="(m, i) in replies" :key="i" class="line" :class="m.role">{{ m.role }}: {{ m.content }}</div>
      <p v-if="problem" class="problem">{{ problem }}</p>
      <p v-if="busy" class="busy">thinking…</p>
    </div>
    <div class="ask">
      <input v-model="draft" placeholder="Type a message" :disabled="busy" @keydown.enter="send" />
      <button class="primary" :disabled="busy || !draft.trim()" @click="send">Send</button>
    </div>
  </div>
</template>

<style scoped>
.openai-compat { display: flex; flex-direction: column; gap: 10px; height: 100%; }
header { display: flex; align-items: center; gap: 10px; }
header .hint { flex: 1; color: var(--text-dim); font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.log { flex: 1; overflow-y: auto; padding: 10px; border: 1px solid var(--line); border-radius: 10px; background: var(--widget-background); }
.log .empty { color: var(--text-dim); }
.log .line { margin-bottom: 8px; white-space: pre-wrap; }
.log .line.user { color: var(--accent); }
.log .problem { color: #ff9a9a; }
.log .busy { color: var(--text-dim); }
.ask { display: flex; gap: 8px; }
.ask input { flex: 1; padding: 8px; border: 1px solid var(--line); border-radius: 8px; background: var(--widget-background); color: var(--text); }
</style>
