<script setup>
// A client edition's door (entitlement.rs): before its rooms open, the member signs in with the
// Library card, the same Google sign-in members use in the public Castle. The Portfolio then says
// which rooms this account may open; an account of another edition is turned away. The public
// Castle never shows this.
// An edition with its own database shows its own doors here instead, when its company features were
// built in (a special edition's build only).
import { computed, ref } from 'vue'
import { memberSignIn, memberSignInCancel, memberSignOut } from '../api/castle.js'
import { edition, editionColours, hasDatabaseDoor } from './edition.js'

const props = defineProps({
  // why the gate is shut, when the core said (another edition, a card not active)
  problem: { type: String, default: '' },
})
const emit = defineEmits(['opened'])

const waiting = ref(false)
const failed = ref('')
const colours = computed(() => editionColours(edition.value))
const style = computed(() => (colours.value ? { '--gate-ground': colours.value.ground, '--gate-accent': colours.value.accent ?? 'var(--accent)' } : {}))

async function signIn() {
  failed.value = ''
  waiting.value = true
  try {
    await memberSignIn()
    emit('opened')
  } catch (e) {
    failed.value = String(e?.message ?? e)
  } finally {
    waiting.value = false
  }
}

async function cancel() {
  try { await memberSignInCancel() } catch {}
}

// another account: sign this one out and start again
async function another() {
  try { await memberSignOut() } catch {}
  emit('opened')
}

// An edition with its own database shows its company features' doors (private, a special edition's
// build only: src/company/DatabaseGate.vue), found here when they were copied in.
const database = computed(() => hasDatabaseDoor(edition.value))
const DatabaseGate = Object.values(import.meta.glob('../company/DatabaseGate.vue', { eager: true, import: 'default' }))[0] ?? null
</script>

<template>
  <div class="edition-gate" :style="style" role="dialog" aria-modal="true" :aria-label="`Sign in to ${edition.name}`">
    <div class="card">
      <p class="gem" aria-hidden="true">◆</p>
      <h1>{{ edition.name }}</h1>
      <component :is="DatabaseGate" v-if="database && DatabaseGate" @opened="emit('opened')" />
      <template v-if="!(database && DatabaseGate)">
      <p class="lead">Sign in with your Library card to open your rooms.</p>
      <button class="primary" :disabled="waiting" @click="signIn">{{ waiting ? 'Waiting for the browser…' : 'Sign in with Google' }}</button>
      <button v-if="waiting" class="link" @click="cancel">Cancel</button>
      <p class="hint">Castle opens the Library in your browser; sign in there with Google, then come back here.</p>
      <!-- the earlier reason waits while a new sign-in is under way -->
      <p v-if="props.problem && !waiting" class="problem" role="alert">{{ props.problem }}</p>
      <button v-if="props.problem && !waiting" class="link" @click="another">Use another account</button>
      <p v-if="failed" class="problem" role="alert">{{ failed }}</p>
      </template>
    </div>
  </div>
</template>

<style scoped>
.edition-gate {
  position: fixed;
  inset: 0;
  z-index: 1000;
  display: grid;
  place-items: center;
  background: var(--gate-ground, var(--bg, #111));
}
.card {
  width: min(420px, 90vw);
  padding: 32px 28px;
  border: 1px solid var(--line);
  border-radius: 14px;
  background: color-mix(in srgb, var(--panel, #1b1b1b) 92%, transparent);
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
}
.gem {
  margin: 0;
  font-size: 28px;
  color: var(--gate-accent, var(--accent));
}
h1 {
  margin: 0;
  font-size: 20px;
  letter-spacing: 0.04em;
  color: var(--text);
}
.lead {
  margin: 0;
  color: var(--text-dim);
}
.primary {
  padding: 8px 18px;
  border-radius: 999px;
  border: 1px solid var(--gate-accent, var(--accent));
  background: color-mix(in srgb, var(--gate-accent, var(--accent)) 24%, transparent);
  color: var(--text);
  font-size: 14px;
  cursor: pointer;
}
.primary:disabled {
  opacity: 0.6;
  cursor: default;
}
.link {
  border: none;
  background: none;
  color: var(--text-dim);
  text-decoration: underline;
  cursor: pointer;
  font-size: 12px;
}
.hint {
  margin: 0;
  font-size: 12px;
  color: var(--text-dim);
}
.problem {
  margin: 0;
  color: var(--warn);
  font-size: 13px;
}
</style>
