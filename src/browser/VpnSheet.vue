<script setup>
// BROWSER's VPN panel (browser_vpn.rs, mapped from the Keep's browser-ad-shield-3): only the browser
// uses it. Your own SoftEther server (its address, port, hub and user here; its password sealed in the
// Credential Manager), the one admin setup that makes Castle's own adapter, the switch, and a line that
// says where things stand. While the VPN is wanted but down the pages wait; they never fall back to
// your own line by themselves. Windows only.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { browserVpnConnect, browserVpnDisconnect, browserVpnServer, browserVpnSetup, browserVpnState } from '../api/castle.js'

const emit = defineEmits(['close', 'state'])

const vpn = ref(null)
const busy = ref(false)
const problem = ref('')
const editing = ref(false)
const form = ref({ host: '', port: 443, hub: 'VPN', user: '', password: '' })
let timer = null

const line = computed(() => {
  const v = vpn.value
  if (!v) return 'Reading the VPN…'
  if (!v.supported) return 'The browser VPN is on Windows only.'
  if (v.doing === 'dropped') return 'VPN dropped - pages wait until it comes back or you switch it off'
  if (!v.installed) return 'Install SoftEther VPN Client (free, from softether.org), then come back here.'
  if (!v.proxy) return "The browser's proxy is not running - restart Castle."
  if (v.doing === 'setting up') return 'Setting up Castle’s own adapter…'
  if (v.doing === 'connecting') return `Connecting to ${v.server?.host ?? 'your server'}… pages wait`
  if (v.connected) return `Connected to ${v.server?.host} - only the browser uses it`
  if (!v.ready) return 'One setup first: Castle makes its own adapter (one admin prompt).'
  if (!v.server || !v.hasPassword) return 'Write your own SoftEther server first.'
  return 'Off - pages use your own connection.'
})

function fill(v) {
  vpn.value = v
  emit('state', v)
  if (v?.server && !editing.value) form.value = { ...v.server, password: '' }
}

async function act(work) {
  busy.value = true
  problem.value = ''
  try {
    fill(await work())
  } catch (reason) {
    problem.value = String(reason)
  } finally {
    busy.value = false
  }
}

const saveServer = () =>
  act(async () => {
    const f = form.value
    const v = await browserVpnServer(f.host, Number(f.port) || 0, f.hub, f.user, f.password)
    editing.value = false
    form.value.password = ''
    return v
  })
const setup = () => act(browserVpnSetup)
const toggle = () => act(() => (vpn.value?.connected || vpn.value?.doing === 'dropped' ? browserVpnDisconnect() : browserVpnConnect()))

onMounted(async () => {
  await act(browserVpnState)
  editing.value = !vpn.value?.server
  // a dropped tunnel shows within a few seconds
  timer = setInterval(() => browserVpnState().then(fill).catch(() => {}), 5000)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <aside class="sheet" role="dialog" aria-label="VPN">
    <header>
      <span class="tag">BROWSER</span>
      <h2>VPN</h2>
      <button class="close" aria-label="Close" @click="emit('close')">×</button>
    </header>

    <p class="state" :class="{ on: vpn?.connected, wait: ['connecting', 'dropped'].includes(vpn?.doing) }">{{ line }}</p>
    <p class="only">Only the browser uses it: the rest of this computer, Castle's own connections and torrents stay on your own line.</p>
    <p v-if="problem" class="problem">{{ problem }}</p>

    <button v-if="vpn?.doing === 'dropped'" class="go" :disabled="busy" @click="toggle">Switch the VPN off</button>
    <template v-if="vpn?.supported && vpn?.installed">
      <button v-if="!vpn.ready" class="go" :disabled="busy" @click="setup">Set up (one admin prompt)</button>
      <template v-else>
        <button v-if="vpn.server && vpn.hasPassword && !editing && vpn.doing !== 'dropped'" class="go" :disabled="busy || vpn.doing === 'connecting'" @click="toggle">
          {{ vpn.connected ? 'Switch the VPN off' : 'Switch the VPN on' }}
        </button>
      </template>

      <section class="server">
        <div class="head">
          <b>Your own SoftEther server</b>
          <button v-if="!editing" class="text" @click="editing = true">Change</button>
        </div>
        <template v-if="editing">
          <label>Address <input v-model="form.host" spellcheck="false" placeholder="vpn.example.org or 203.0.113.7" /></label>
          <label>Port <input v-model.number="form.port" type="number" min="1" max="65535" /></label>
          <label>Hub <input v-model="form.hub" spellcheck="false" /></label>
          <label>User <input v-model="form.user" spellcheck="false" /></label>
          <label>Password <input v-model="form.password" type="password" :placeholder="vpn.hasPassword ? 'kept - type to replace it' : ''" /></label>
          <div class="buttons">
            <button class="go" :disabled="busy" @click="saveServer">Keep</button>
            <button v-if="vpn.server" class="text" @click="editing = false">Cancel</button>
          </div>
        </template>
        <p v-else-if="vpn.server" class="kept">{{ vpn.server.host }}:{{ vpn.server.port }} · hub {{ vpn.server.hub }} · {{ vpn.server.user }}{{ vpn.hasPassword ? '' : ' · no password yet' }}</p>
      </section>
    </template>
  </aside>
</template>

<style scoped>
.sheet {
  position: absolute;
  z-index: 30;
  top: 54px;
  right: 14px;
  bottom: 14px;
  width: min(460px, calc(100% - 28px));
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px 18px;
  border-radius: 16px;
  border: 1px solid color-mix(in srgb, var(--accent) 35%, transparent);
  background: color-mix(in srgb, var(--background) 97%, transparent);
  box-shadow: 0 18px 50px rgba(0, 0, 0, 0.6);
  color: var(--text);
  overflow-y: auto;
}
header {
  display: flex;
  align-items: center;
  gap: 10px;
}
header h2 {
  flex: 1;
  margin: 0;
  font-size: 17px;
}
.tag {
  font-size: 10.5px;
  letter-spacing: 0.12em;
  color: var(--text-dim);
}
.close {
  border: 0;
  background: transparent;
  color: var(--text);
  font-size: 20px;
  cursor: pointer;
}
.state {
  margin: 0;
  padding: 10px 12px;
  border-radius: 10px;
  border: 1px solid var(--line);
}
.state.on {
  border-color: rgba(126, 224, 180, 0.6);
  color: #7ee0b4;
}
.state.wait {
  border-color: rgba(245, 180, 82, 0.6);
  color: #f5b452;
}
.only {
  margin: 0;
  font-size: 12px;
  color: var(--text-dim);
}
.problem {
  margin: 0;
  color: #e65a6e;
}
.go {
  align-self: flex-start;
  padding: 7px 16px;
  border: 0;
  border-radius: 9px;
  background: var(--accent);
  color: var(--background);
  font: inherit;
  font-weight: 600;
  cursor: pointer;
}
.go:disabled {
  opacity: 0.6;
  cursor: default;
}
.server {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px;
  border: 1px solid var(--line);
  border-radius: 12px;
}
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
label {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 12.5px;
  color: var(--text-dim);
}
label input {
  flex: 1;
  min-width: 0;
  padding: 6px 9px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--background) 70%, transparent);
  color: var(--text);
  font: inherit;
}
.buttons {
  display: flex;
  gap: 8px;
}
.text {
  padding: 4px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font: inherit;
  font-size: 12.5px;
  cursor: pointer;
}
.kept {
  margin: 0;
  font-size: 12.5px;
}
</style>
