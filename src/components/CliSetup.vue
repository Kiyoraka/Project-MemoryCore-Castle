<script setup>
// One app the companion can think with, made ready with no terminal: Install (with its progress), Sign in through the
// member's own browser, Check again. Shared by the first setup and Settings > Companion.
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { SETUP_INSTALL_EVENT, clipboardCopy, openUrl, setupInstallCli, setupSignIn, setupSignInCancel } from '../api/castle.js'

const props = defineProps({
  // what setup_check_cli said of the app
  check: { type: Object, required: true },
  // the app's name for its account ("Google", "xAI"); '' for one that signs in from its Log
  account: { type: String, default: '' },
  recheck: { type: Function, required: true },
})
const emit = defineEmits(['update:check', 'busy'])

const doing = ref('') // '' | 'install' | 'sign-in'
const line = ref('')
const problem = ref('')
const copied = ref(false)
// "grok 1.0.116 (d45bc0d)" -> "1.0.116"
const version = computed(() => props.check.version?.match(/\d+(\.\d+)+/)?.[0] ?? props.check.version)
const canSignIn = computed(() => props.check.installed && !!props.account && props.check.signedIn !== true)
watch(() => props.check.cli, () => {
  problem.value = ''
  line.value = ''
})
watch(doing, (now) => emit('busy', !!now))
onBeforeUnmount(() => {
  if (doing.value === 'sign-in') setupSignInCancel().catch(() => {})
  // nobody is left to say it is over, and the page would keep its other apps locked
  if (doing.value) emit('busy', false)
})

async function run(what, work) {
  if (doing.value) return
  doing.value = what
  line.value = ''
  problem.value = ''
  try {
    emit('update:check', await work())
  } catch (reason) {
    problem.value = String(reason?.message ?? reason)
  } finally {
    doing.value = ''
  }
}
const install = () => run('install', async () => {
  const { cli } = props.check
  const stop = await listen(SETUP_INSTALL_EVENT, (e) => {
    if (e.payload?.cli === cli) line.value = String(e.payload.line ?? '').slice(0, 120)
  }).catch(() => () => {})
  try {
    return await setupInstallCli(cli)
  } finally {
    stop()
  }
})
const signIn = () => run('sign-in', () => setupSignIn(props.check.cli))
async function copy() {
  await clipboardCopy(props.check.installCommand).catch(() => {})
  copied.value = true
  setTimeout(() => (copied.value = false), 2000)
}
</script>

<template>
  <div class="cli-setup">
    <template v-if="!check.installed">
      <p class="warn">{{ check.label }} is not installed yet.<template v-if="!check.canInstall"> It installs from its maker's own page; then press Check again.</template></p>
      <div v-if="check.canInstall" class="row">
        <button class="primary" :disabled="!!doing" @click="install">{{ doing === 'install' ? `Installing ${check.label}…` : problem ? 'Try again' : `Install ${check.label}` }}</button>
        <span v-if="doing === 'install'" class="hint" role="status">{{ line || 'This can take a minute.' }}</span>
      </div>
      <div v-if="check.installPage && (!check.canInstall || problem)" class="row"><button :class="{ primary: !check.canInstall }" @click="openUrl(check.installPage)">Open install page</button></div>
      <details v-if="check.canInstall">
        <summary>Or in a terminal</summary>
        <div class="row"><code>{{ check.installCommand }}</code><button @click="copy">{{ copied ? 'Copied ✓' : 'Copy' }}</button></div>
      </details>
    </template>
    <template v-else>
      <p class="good">✓ {{ check.label }} is installed{{ version ? ` (${version})` : '' }}.</p>
      <p v-if="check.signedIn" class="good">✓ Signed in.</p>
      <div v-else-if="canSignIn" class="row">
        <button class="primary" :disabled="!!doing" @click="signIn">{{ doing === 'sign-in' ? 'Waiting for your browser…' : `Sign in with ${account}` }}</button>
        <button v-if="doing === 'sign-in'" @click="setupSignInCancel()">Cancel</button>
        <span v-else class="hint">Your browser opens. Castle never sees your password.</span>
      </div>
      <p v-else-if="check.signedIn === false" class="warn">Not signed in yet. {{ check.signInHint }}</p>
    </template>
    <p v-if="problem" class="warn" role="alert">{{ problem }}</p>
    <button :disabled="!!doing" @click="recheck()">Check again</button>
  </div>
</template>

<style scoped>
.cli-setup { display: flex; flex-direction: column; align-items: flex-start; gap: 8px; }
.row { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
p { margin: 0; font-size: 13px; }
.warn { color: var(--warn); }
.good { color: var(--good); }
.hint, summary { color: var(--text-dim); font-size: 12.5px; }
summary { cursor: pointer; }
code { padding: 5px 9px; border: 1px solid var(--line); border-radius: 8px; font-size: 12px; overflow-wrap: anywhere; }
button { padding: 6px 12px; border: 1px solid var(--line); border-radius: 8px; background: none; color: var(--text); font: inherit; font-size: 13px; cursor: pointer; }
button.primary { border-color: var(--accent); background: var(--accent); color: #07142e; font-weight: 600; }
button:disabled { opacity: 0.55; cursor: default; }
</style>
