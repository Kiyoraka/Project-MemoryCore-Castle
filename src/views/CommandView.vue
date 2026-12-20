<script setup>
// COMMAND: the member's other computers that run a node. One card per node: what it says about
// itself, its machine, its conversations and projects. A node's key is kept by Windows (nodes.rs)
// and never comes back here; the page only knows whether one is kept.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { commandNodeAdd, commandNodePair, commandNodeHostKey, commandThisNode, commandThisNodeSet, commandThisNodeCode, commandNodeUpdateTools, onNodeUpdateStep, commandNodeMemoryStatus, commandNodeMemorySync, commandNodeProjectAdd, commandNodeProjectRemove, commandNodeSetup, onNodeSetupStep, commandNodeRemove, commandNodeRename, commandNodeSetKey, commandNodeStatus, commandNodes, commandSessionLeave, commandSessionStart, commandSessionStop } from '../api/castle.js'
import TerminalPanel from '../components/TerminalPanel.vue'
import GlassSelect from '../components/GlassSelect.vue'
import { HIGH, ADD_WAYS, thisNodeLine, addProblem, pairProblem, pairedNotice, setupProblem, duration, hardwareLines, memoryLine, meters, onLinux, updateLines, sortedSessions, summary, toolLabel, when } from './command/command.js'
import '../components/automations/roomcard.css'

const TOOL_OPTIONS = [
  { value: '', label: "The node's default" },
  { value: 'claude', label: 'Claude Code' },
  { value: 'codex', label: 'Codex' },
  { value: 'agy', label: 'Antigravity' },
  { value: 'grok', label: 'Grok' },
]

const props = defineProps({
  companion: { type: String, default: 'Your companion' },
  // the room is the one showing: nodes are asked only then
  visible: { type: Boolean, default: true },
  cli: { type: String, default: 'claude' },
  settingsStamp: { type: Number, default: 0 },
})

// A node is asked again this often while the room shows.
const POLL_MS = 15000

const nodes = ref([])
// This computer is a node (this_node.rs): the switch, its words, and a code for another Castle
const thisNode = ref(null)
const thisBusy = ref(false)
const thisProblem = ref('')
const thisCode = ref(null)
// what each node last said, by id: { answer } or { problem }
const said = ref({})
// her memory on each node: { [id]: { status, busy, problem, done } }
const memory = ref({})

function setMemory(id, part) {
  memory.value = { ...memory.value, [id]: { ...memory.value[id], ...part } }
}

async function readMemory(node) {
  try {
    setMemory(node.id, { status: await commandNodeMemoryStatus(node.id) })
  } catch {
    // a node too old for memory, or not answering: the card already says why
  }
}

async function syncMemory(node) {
  setMemory(node.id, { busy: true, problem: '', done: '' })
  try {
    const r = await commandNodeMemorySync(node.id)
    const home = r.broughtHome ? `, ${r.broughtHome} brought home` : ''
    const lost = r.notKept ? ` ${r.notKept} saved there had a name Castle cannot keep and were let go.` : ''
    setMemory(node.id, { done: `${r.sentFiles} files and ${r.sentSections} sections sent${home}.${lost}` })
    await readMemory(node)
    return true
  } catch (e) {
    setMemory(node.id, { problem: String(e) })
    return false
  } finally {
    setMemory(node.id, { busy: false })
  }
}
const asking = ref({})
const problem = ref('')
const adding = ref(false)
const form = ref({ name: '', url: '', key: '' })
// how a node is added: 'setup' (over SSH), 'code' (a pairing code the node showed) or 'key' (a key pasted)
const addWay = ref('setup')
const pairForm = ref({ name: '', url: '', code: '' })
// a quiet line after an add, such as "paired as a plain rig"
const notice = ref('')
const setupForm = ref({ name: '', address: '', user: '', port: 22, sudoPassword: '', ownNetwork: false })
const setupStep = ref('')
// the computer's SSH key, waiting for the member's yes before anything is sent: { keys, lines, for }
const hostKey = ref(null)
// the project form on one card: { id, name, folder, cli, problem }; a project pressed once to remove: 'node/name'
const projectForm = ref(null)
const removingProject = ref('')
const formProblem = ref('')
const busy = ref(false)
// the card being renamed or given a new key: { id, what: 'rename' | 'key', value }
const editing = ref(null)
// the node whose Remove was pressed once
const removing = ref(null)
let timer

// The conversation shown in the room: { node, session, nodeName, project }, or null for the cards.
const open = ref(null)
const logOpen = ref(false)
const openRunning = ref(false)
const ending = ref(false)

function openConversation(node, s) {
  removing.value = null
  editing.value = null
  logOpen.value = false
  ending.value = false
  open.value = { node: node.id, session: s.id, nodeName: node.name, project: s.project }
}

// Update tools on a Linux node, over SSH: { id, user, port, password, busy, step, lines, problem }
const updating = ref(null)

function openUpdate(node) {
  updating.value = updating.value?.id === node.id ? null : { id: node.id, user: '', port: 22, password: '', busy: false, step: '', lines: [], problem: '' }
}

async function updateTools() {
  const u = updating.value
  if (!u) return
  if (!u.user.trim()) {
    u.problem = 'Type the SSH user of that computer.'
    return
  }
  u.busy = true
  u.problem = ''
  u.lines = []
  const stop = await onNodeUpdateStep((e) => {
    if (updating.value) updating.value.step = e.step
  })
  try {
    const tools = await commandNodeUpdateTools({ id: u.id, user: u.user.trim(), port: Number(u.port) || 22, password: u.password || null })
    u.lines = updateLines(tools)
  } catch (e) {
    u.problem = String(e)
  } finally {
    stop()
    // the password is used once and forgotten
    u.password = ''
    u.busy = false
    u.step = ''
  }
}

// the project pressed, waiting for the person to choose how freely she may act: { id, name }
const choosing = ref(null)

function chooseMode(node, project) {
  choosing.value = choosing.value?.id === node.id && choosing.value?.name === project.name ? null : { id: node.id, name: project.name }
}

async function startIn(node, project, mode) {
  choosing.value = null
  busy.value = true
  try {
    // she wakes there with today's memory; a failed send is said on the card and the start goes on
    await syncMemory(node)
    const s = await commandSessionStart(node.id, project.name, mode)
    openConversation(node, { id: s.id, project: project.name })
    // a fresh conversation may ask its start-up questions first: the Log shows them
    logOpen.value = true
    ask(node)
  } catch (e) {
    said.value = { ...said.value, [node.id]: { ...said.value[node.id], problem: String(e) } }
  } finally {
    busy.value = false
  }
}

function leave() {
  if (open.value) commandSessionLeave(open.value.node, open.value.session).catch(() => {})
  open.value = null
  refresh()
}

async function endConversation() {
  if (!open.value) return
  if (!ending.value) {
    ending.value = true
    return
  }
  try {
    await commandSessionStop(open.value.node, open.value.session)
  } catch (e) {
    problem.value = String(e)
  }
  ending.value = false
}

const empty = computed(() => nodes.value.length === 0)

async function loadList() {
  try {
    nodes.value = await commandNodes()
    problem.value = ''
  } catch (e) {
    problem.value = String(e)
  }
}

async function ask(node) {
  if (!node.hasKey) {
    said.value = { ...said.value, [node.id]: { problem: 'No key is kept for this node yet: press New key.' } }
    return
  }
  asking.value = { ...asking.value, [node.id]: true }
  try {
    const answer = await commandNodeStatus(node.id)
    said.value = { ...said.value, [node.id]: { answer } }
    readMemory(node)
  } catch (e) {
    said.value = { ...said.value, [node.id]: { problem: String(e) } }
  } finally {
    asking.value = { ...asking.value, [node.id]: false }
  }
}

async function askAll() {
  await Promise.all(nodes.value.map(ask))
}

async function refresh() {
  commandThisNode().then((s) => { thisNode.value = s }).catch(() => {})
  await loadList()
  await askAll()
}

async function setThisNode(on) {
  thisBusy.value = true
  thisProblem.value = ''
  thisCode.value = null
  if (thisNode.value) thisNode.value = { ...thisNode.value, on }
  try {
    thisNode.value = await commandThisNodeSet(on)
    await refresh()
  } catch (e) {
    thisProblem.value = String(e)
    commandThisNode().then((s) => { thisNode.value = s }).catch(() => {})
  } finally {
    thisBusy.value = false
  }
}

async function showThisCode() {
  thisProblem.value = ''
  try {
    thisCode.value = await commandThisNodeCode()
  } catch (e) {
    thisProblem.value = String(e)
  }
}

function startPolling() {
  stopPolling()
  if (props.visible) timer = setInterval(askAll, POLL_MS)
}
function stopPolling() {
  if (timer) clearInterval(timer)
  timer = null
}

watch(
  () => props.visible,
  (now) => {
    if (now) refresh()
    startPolling()
  },
)
onMounted(async () => {
  await refresh()
  startPolling()
})
onBeforeUnmount(() => {
  stopPolling()
  if (open.value) commandSessionLeave(open.value.node, open.value.session).catch(() => {})
})

async function add() {
  formProblem.value = addProblem(form.value)
  if (formProblem.value) return
  busy.value = true
  try {
    const node = await commandNodeAdd(form.value.name, form.value.url, form.value.key)
    form.value = { name: '', url: '', key: '' }
    adding.value = false
    await loadList()
    await ask(node)
  } catch (e) {
    formProblem.value = String(e)
  } finally {
    busy.value = false
  }
}

async function pairNode() {
  formProblem.value = pairProblem(pairForm.value)
  if (formProblem.value) return
  busy.value = true
  try {
    const { node, approver } = await commandNodePair(pairForm.value.name, pairForm.value.url, pairForm.value.code)
    pairForm.value = { name: '', url: '', code: '' }
    adding.value = false
    notice.value = pairedNotice(node.name, approver)
    await loadList()
    await ask(node)
  } catch (e) {
    formProblem.value = String(e)
  } finally {
    busy.value = false
  }
}

// the address, user and port the confirmed key belongs to: a change of any of them asks again
const hostKeyFor = (f) => `${f.user.trim()}@${f.address.trim()}:${Number(f.port)}`

async function setUp() {
  formProblem.value = setupProblem(setupForm.value)
  if (formProblem.value) return
  const f = setupForm.value
  let trustedKeys = []
  if (hostKey.value && hostKey.value.for === hostKeyFor(f)) {
    trustedKeys = hostKey.value.lines
  } else {
    // first: the computer's SSH key, shown to the member before Castle sends anything to it
    hostKey.value = null
    busy.value = true
    setupStep.value = "Asking for the computer's SSH key"
    try {
      const seen = await commandNodeHostKey(f.address.trim(), f.user.trim(), Number(f.port))
      if (!seen.known) {
        hostKey.value = { ...seen, for: hostKeyFor(f) }
        return
      }
    } catch (e) {
      formProblem.value = String(e)
      return
    } finally {
      setupStep.value = ''
      busy.value = false
    }
  }
  busy.value = true
  setupStep.value = 'Starting'
  const stop = await onNodeSetupStep(({ step }) => { setupStep.value = step })
  try {
    const node = await commandNodeSetup({
      name: f.name.trim(),
      address: f.address.trim(),
      user: f.user.trim(),
      port: Number(f.port),
      sudoPassword: f.sudoPassword || null,
      ownNetwork: f.ownNetwork,
      trustedKeys,
    })
    setupForm.value = { name: '', address: '', user: '', port: 22, sudoPassword: '', ownNetwork: false }
    hostKey.value = null
    adding.value = false
    await loadList()
    await ask(node)
  } catch (e) {
    formProblem.value = String(e)
  } finally {
    // the password is not kept in the page after the try either
    setupForm.value.sudoPassword = ''
    stop()
    setupStep.value = ''
    busy.value = false
  }
}

function openProjectForm(node) {
  removingProject.value = ''
  projectForm.value = { id: node.id, name: '', folder: '', cli: '', problem: '' }
}

async function addProject(node) {
  const f = projectForm.value
  if (!f.name.trim()) {
    f.problem = 'Give the project a name.'
    return
  }
  busy.value = true
  try {
    await commandNodeProjectAdd(node.id, f.name.trim(), f.folder.trim(), f.cli)
    projectForm.value = null
    await ask(node)
  } catch (e) {
    f.problem = String(e)
  } finally {
    busy.value = false
  }
}

async function removeProject(node, p) {
  const which = `${node.id}/${p.name}`
  if (removingProject.value !== which) {
    removingProject.value = which
    return
  }
  removingProject.value = ''
  busy.value = true
  try {
    await commandNodeProjectRemove(node.id, p.name)
    await ask(node)
  } catch (e) {
    problem.value = String(e)
  } finally {
    busy.value = false
  }
}

function edit(node, what) {
  removing.value = null
  editing.value = { id: node.id, what, value: what === 'rename' ? node.name : '', problem: '' }
}

async function saveEdit(node) {
  const e = editing.value
  if (!e) return
  busy.value = true
  try {
    if (e.what === 'rename') await commandNodeRename(node.id, e.value)
    else await commandNodeSetKey(node.id, e.value)
    editing.value = null
    await loadList()
    await ask(nodes.value.find((n) => n.id === node.id) ?? node)
  } catch (err) {
    editing.value = { ...e, problem: String(err) }
  } finally {
    busy.value = false
  }
}

async function remove(node) {
  if (removing.value !== node.id) {
    editing.value = null
    removing.value = node.id
    return
  }
  busy.value = true
  try {
    await commandNodeRemove(node.id)
    removing.value = null
    const next = { ...said.value }
    delete next[node.id]
    said.value = next
    await loadList()
  } catch (e) {
    problem.value = String(e)
  } finally {
    busy.value = false
  }
}

const answerOf = (node) => said.value[node.id]?.answer
const problemOf = (node) => said.value[node.id]?.problem
const sessionsOf = (node) => sortedSessions(answerOf(node)?.sessions).slice(0, 8)
const projectsOf = (node) => answerOf(node)?.projects ?? []
const metersOf = (node) => meters(answerOf(node)?.vitals)
const hardwareOf = (node) => hardwareLines(answerOf(node)?.hardware)
const machineOf = (node) => {
  const v = answerOf(node)?.vitals
  if (!v) return ''
  return [v.host, v.os, v.uptimeSeconds ? `up ${duration(v.uptimeSeconds)}` : ''].filter(Boolean).join(' · ')
}
</script>

<template>
  <section class="command" aria-label="Command">
    <header class="head">
      <div>
        <h1>COMMAND</h1>
        <p class="quiet">Your other computers that run a node. {{ companion }} can wake there, and you can see and steer it from here.</p>
      </div>
      <div class="head-actions">
        <button class="ghost" :disabled="busy" @click="refresh">Refresh</button>
        <button v-if="!adding" class="primary" @click="adding = true; notice = ''">Add a node</button>
      </div>
    </header>

    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
    <p v-if="notice" class="quiet" role="status">{{ notice }}</p>

    <section v-if="open" class="castle-room-card live conversation">
      <header class="conv-head">
        <button class="ghost small-button" @click="leave">&larr; Nodes</button>
        <div class="node-title">
          <h2>{{ open.nodeName }} · {{ open.project }}</h2>
          <p class="quiet small">{{ openRunning ? `${companion} is awake there` : 'This conversation is not awake' }}</p>
        </div>
        <button class="ghost small-button" :class="{ on: logOpen }" :aria-pressed="logOpen" @click="logOpen = !logOpen">Log</button>
        <button v-if="openRunning" class="ghost small-button" :class="{ danger: ending }" @click="endConversation">{{ ending ? 'Press again to end it' : 'End' }}</button>
      </header>
      <div class="conv-body">
        <TerminalPanel
          :key="open.node + open.session"
          :node="{ node: open.node, session: open.session }"
          :shown="visible"
          :show-log="logOpen"
          :companion="companion"
          :cli="cli"
          :settings-stamp="settingsStamp"
          @view="logOpen = $event === 'log'"
          @running="openRunning = $event"
        />
      </div>
    </section>

    <template v-else>
    <section v-if="thisNode" class="castle-room-card this-node" aria-label="This computer">
      <header class="node-head">
        <div class="node-title">
          <h2>This computer is a node</h2>
          <p class="quiet small" role="status">{{ thisNodeLine(thisNode) }}</p>
        </div>
        <button
          v-if="thisNode.supported"
          class="small-button"
          :class="{ on: thisNode.on }"
          role="switch"
          :aria-checked="thisNode.on"
          :disabled="thisBusy || (!thisNode.on && !thisNode.program?.released && !thisNode.program?.local)"
          @click="setThisNode(!thisNode.on)"
        >{{ thisBusy ? 'Working…' : thisNode.on ? 'On' : 'Off' }}</button>
      </header>
      <p v-if="thisProblem" class="problem small" role="alert">{{ thisProblem }}</p>
      <div v-if="thisNode.running" class="actions">
        <button class="ghost small-button" @click="showThisCode">Pairing code for another Castle</button>
      </div>
      <p v-if="thisCode" class="quiet small">
        Code <strong class="code">{{ thisCode.code }}</strong>, for 10 minutes, once. On the other Castle: Add a node &gt; I have a pairing code<span v-if="thisCode.addresses.length">, address {{ thisCode.addresses.join(' or ') }}</span><span v-else> (this computer has no Tailscale address, so another computer may not reach it)</span>.
      </p>
    </section>
    <form v-if="adding && addWay === 'setup'" class="castle-room-card add" @submit.prevent="setUp">
      <h2>Add a node</h2>
      <div class="ways" role="tablist">
        <button v-for="w in ADD_WAYS" :key="w.id" type="button" role="tab" class="small-button" :class="{ on: addWay === w.id }" :aria-selected="addWay === w.id" :disabled="busy" @click="addWay = w.id; formProblem = ''">{{ w.label }}</button>
      </div>
      <p class="quiet">Castle signs in to that Linux computer with your own SSH key, as <code>ssh</code> does in a terminal, and sets the node up there: its own user with no sudo, a service that starts with the computer, and a key for this Castle that goes straight into Windows Credential Manager.</p>
      <div class="fields">
        <label>Name <input v-model="setupForm.name" maxlength="40" placeholder="Home server" autocomplete="off" :disabled="busy" /></label>
        <label class="wide">Address <input v-model="setupForm.address" placeholder="my-server or 100.64.0.7" autocomplete="off" spellcheck="false" :disabled="busy" /></label>
        <label>SSH user <input v-model="setupForm.user" placeholder="you" autocomplete="off" spellcheck="false" :disabled="busy" /></label>
        <label>SSH port <input v-model="setupForm.port" type="number" min="1" max="65535" :disabled="busy" /></label>
        <label class="wide">sudo password <input v-model="setupForm.sudoPassword" type="password" autocomplete="off" placeholder="leave empty for root, or when sudo asks none" :disabled="busy" /></label>
        <label class="wide check"><input v-model="setupForm.ownNetwork" type="checkbox" :disabled="busy" /> This is my own network (needed for an address that is not Tailscale: the key travels without encryption there)</label>
      </div>
      <p class="quiet small">The sudo password goes to that computer over SSH once and is kept nowhere.</p>
      <div v-if="hostKey && hostKey.for === hostKeyFor(setupForm)" class="host-key" role="alertdialog" aria-label="The computer's SSH key">
        <p>Castle has not met this computer before. It shows this SSH key:</p>
        <p v-for="k in hostKey.keys" :key="k.fingerprint" class="small"><code>{{ k.kind }}</code> <strong class="fp">{{ k.fingerprint }}</strong></p>
        <p class="quiet small">On that computer, <code>ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub</code> prints its own. If they match, it is your computer. If not, something is in between: do not go on.</p>
      </div>
      <p v-if="busy && setupStep" class="quiet" role="status">{{ setupStep }}&hellip;</p>
      <p v-if="formProblem" class="problem" role="alert">{{ formProblem }}</p>
      <div class="actions">
        <button type="submit" class="primary" :disabled="busy">{{ hostKey && hostKey.for === hostKeyFor(setupForm) ? 'They match: set it up' : 'Set it up' }}</button>
        <button type="button" class="ghost" :disabled="busy" @click="adding = false; formProblem = ''; hostKey = null">Cancel</button>
      </div>
    </form>

    <form v-if="adding && addWay === 'code'" class="castle-room-card add" @submit.prevent="pairNode">
      <h2>Add a node</h2>
      <div class="ways" role="tablist">
        <button v-for="w in ADD_WAYS" :key="w.id" type="button" role="tab" class="small-button" :class="{ on: addWay === w.id }" :aria-selected="addWay === w.id" :disabled="busy" @click="addWay = w.id; formProblem = ''">{{ w.label }}</button>
      </div>
      <p class="quiet">On that computer, double-click <code>castle-node.exe</code> (or run <code>castle-node pair</code> where the node already runs). It shows a code for ten minutes and the addresses it answers on. The first Castle to pair becomes that node's main Castle; the key goes straight into Windows Credential Manager.</p>
      <div class="fields">
        <label>Name <input v-model="pairForm.name" maxlength="40" placeholder="Laptop" autocomplete="off" :disabled="busy" /></label>
        <label class="wide">Address <input v-model="pairForm.url" placeholder="http://100.64.0.1:5188" autocomplete="off" spellcheck="false" :disabled="busy" /></label>
        <label>Pairing code <input v-model="pairForm.code" maxlength="12" placeholder="K7MQ-42XZ" autocomplete="off" spellcheck="false" :disabled="busy" /></label>
      </div>
      <p v-if="formProblem" class="problem" role="alert">{{ formProblem }}</p>
      <div class="actions">
        <button type="submit" class="primary" :disabled="busy">Pair</button>
        <button type="button" class="ghost" :disabled="busy" @click="adding = false; formProblem = ''">Cancel</button>
      </div>
    </form>

    <form v-if="adding && addWay === 'key'" class="castle-room-card add" @submit.prevent="add">
      <h2>Add a node</h2>
      <div class="ways" role="tablist">
        <button v-for="w in ADD_WAYS" :key="w.id" type="button" role="tab" class="small-button" :class="{ on: addWay === w.id }" :aria-selected="addWay === w.id" :disabled="busy" @click="addWay = w.id; formProblem = ''">{{ w.label }}</button>
      </div>
      <p class="quiet">On that computer, make a key for this Castle (the node's <code>rig add</code>), then paste it here. Castle keeps the key in Windows Credential Manager and sends it only to this address.</p>
      <div class="fields">
        <label>Name <input v-model="form.name" maxlength="40" placeholder="Home server" autocomplete="off" /></label>
        <label class="wide">Address <input v-model="form.url" placeholder="http://100.64.0.1:5187" autocomplete="off" spellcheck="false" /></label>
        <label class="wide">Key <input v-model="form.key" type="password" autocomplete="off" spellcheck="false" placeholder="the key the node gave" /></label>
      </div>
      <p v-if="formProblem" class="problem" role="alert">{{ formProblem }}</p>
      <div class="actions">
        <button type="submit" class="primary" :disabled="busy">Add</button>
        <button type="button" class="ghost" @click="adding = false; formProblem = ''">Cancel</button>
      </div>
    </form>

    <p v-if="empty && !adding" class="quiet lone">No node yet. A node is a small program on another computer of yours; add one with its address and key.</p>

    <div class="cards">
      <article v-for="node in nodes" :key="node.id" class="castle-room-card node" :class="{ live: answerOf(node) && !problemOf(node) }">
        <header class="node-head">
          <span class="dot" :class="{ on: answerOf(node) && !problemOf(node), off: problemOf(node) }" aria-hidden="true"></span>
          <div class="node-title">
            <h2>{{ node.name }}</h2>
            <p class="quiet small">{{ node.url }}</p>
          </div>
          <span v-if="asking[node.id]" class="quiet small">asking…</span>
        </header>

        <p v-if="problemOf(node)" class="problem small" role="status">{{ problemOf(node) }}</p>
        <template v-else-if="answerOf(node)">
          <p class="quiet small">{{ summary(answerOf(node)) }}</p>
          <p v-if="machineOf(node)" class="quiet small">{{ machineOf(node) }}</p>
          <template v-if="hardwareOf(node)">
            <p v-if="hardwareOf(node).what" class="quiet small">{{ hardwareOf(node).what }}</p>
            <p v-if="hardwareOf(node).goodFor" class="good small" title="What this machine can do well, by its graphics memory (guidance, not a promise)">{{ hardwareOf(node).goodFor }}</p>
          </template>

          <div v-if="metersOf(node).length" class="meters">
            <div v-for="m in metersOf(node)" :key="m.label" class="meter">
              <span class="m-label">{{ m.label }}</span>
              <span class="m-text">{{ m.text }}</span>
              <span class="bar"><span :class="{ high: m.percent >= HIGH }" :style="{ width: Math.max(2, m.percent) + '%' }"></span></span>
            </div>
          </div>

          <h3>Conversations</h3>
          <p v-if="!sessionsOf(node).length" class="quiet small">None yet.</p>
          <ul v-else class="sessions">
            <li v-for="s in sessionsOf(node)" :key="s.id" :class="{ awake: s.running }">
              <button class="s-open" :title="s.running ? 'Open this conversation' : 'Open it, and wake it there again'" @click="openConversation(node, s)">
                <span class="s-dot" aria-hidden="true"></span>
                <span class="s-project">{{ s.project }}</span>
                <span v-if="s.cli && s.cli !== 'claude'" class="quiet small">{{ toolLabel(s.cli) }}</span>
                <span v-if="s.mode === 'bypass'" class="ask small" title="Nothing is checked in this conversation">skips permissions</span>
                <span v-else-if="s.mode === 'manual'" class="quiet small">manual</span>
                <span class="quiet small">{{ s.running ? 'awake' : 'ended' }} · {{ when(s.startedAtUtc) }}</span>
                <span v-if="s.asking" class="ask small">asks a question</span>
              </button>
            </li>
          </ul>

          <h3>Memory</h3>
          <div class="memory-row">
            <span class="small" :class="{ quiet: !memory[node.id]?.status }">{{ memoryLine(memory[node.id]?.status) || 'Not read yet' }}</span>
            <button class="ghost small-button" :disabled="busy || memory[node.id]?.busy" :title="`Bring home what ${companion} saved there, then send what wakes here`" @click="syncMemory(node)">
              {{ memory[node.id]?.busy ? 'Sending…' : memory[node.id]?.status?.lastImportUtc ? 'Send again' : `Send ${companion}'s memory` }}
            </button>
          </div>
          <p v-if="memory[node.id]?.problem" class="problem small">{{ memory[node.id].problem }}</p>
          <p v-else-if="memory[node.id]?.done" class="quiet small">{{ memory[node.id].done }}</p>

          <h3>Projects</h3>
          <p v-if="!projectsOf(node).length" class="quiet small">The node has no projects yet.</p>
          <div v-else class="projects">
            <span v-for="p in projectsOf(node)" :key="p.name" class="project">
              <button class="ghost small-button" :disabled="busy" :title="`Start a new conversation in ${p.name} (${p.folder}) with ${toolLabel(p.cli) || 'its tool'}`" @click="chooseMode(node, p)">+ {{ p.name }}<span v-if="p.cli" class="tool"> · {{ toolLabel(p.cli) }}</span></button>
              <button
                class="ghost small-button remove"
                :class="{ danger: removingProject === `${node.id}/${p.name}` }"
                :disabled="busy"
                :title="`Take ${p.name} off this node's list (its folder stays)`"
                :aria-label="`Remove project ${p.name}`"
                @click="removeProject(node, p)"
              >{{ removingProject === `${node.id}/${p.name}` ? 'Press again to remove' : '×' }}</button>
            </span>
          </div>
          <div v-if="choosing && choosing.id === node.id" class="modes" role="group" :aria-label="`How freely may ${companion} act in ${choosing.name}?`">
            <p class="small">How freely may {{ companion }} act in <strong>{{ choosing.name }}</strong>?</p>
            <button class="primary small-button" :disabled="busy" @click="startIn(node, projectsOf(node).find((p) => p.name === choosing.name), 'auto')">Auto</button>
            <span class="quiet small">ordinary work goes on; she stops and asks before anything risky</span>
            <button class="ghost small-button" :disabled="busy" @click="startIn(node, projectsOf(node).find((p) => p.name === choosing.name), 'manual')">Manual</button>
            <span class="quiet small">she asks before every change</span>
            <button class="ghost small-button danger" :disabled="busy" @click="startIn(node, projectsOf(node).find((p) => p.name === choosing.name), 'bypass')">Skip permissions</button>
            <span class="quiet small">nothing is checked: files, commands and the account's connectors, without asking</span>
          </div>
          <form v-if="projectForm && projectForm.id === node.id" class="project-form" @submit.prevent="addProject(node)">
            <label>Name <input v-model="projectForm.name" maxlength="40" placeholder="notes" autocomplete="off" :disabled="busy" /></label>
            <label>Folder there <input v-model="projectForm.folder" placeholder="empty: the node makes one" autocomplete="off" spellcheck="false" :disabled="busy" /></label>
            <label>Tool
              <GlassSelect v-model="projectForm.cli" :options="TOOL_OPTIONS" :disabled="busy" aria-label="Tool" />
            </label>
            <p v-if="projectForm.problem" class="problem small" role="alert">{{ projectForm.problem }}</p>
            <div class="actions">
              <button type="submit" class="primary small-button" :disabled="busy">Add</button>
              <button type="button" class="ghost small-button" @click="projectForm = null">Cancel</button>
            </div>
          </form>
          <button v-else class="ghost small-button add-project" :disabled="busy" @click="openProjectForm(node)">+ Add a project</button>
        </template>

        <div v-if="editing && editing.id === node.id" class="edit">
          <label v-if="editing.what === 'rename'">Name <input v-model="editing.value" maxlength="40" @keydown.enter.prevent="saveEdit(node)" /></label>
          <label v-else>New key <input v-model="editing.value" type="password" autocomplete="off" spellcheck="false" @keydown.enter.prevent="saveEdit(node)" /></label>
          <p v-if="editing.problem" class="problem small" role="alert">{{ editing.problem }}</p>
          <div class="actions">
            <button class="primary" :disabled="busy" @click="saveEdit(node)">Save</button>
            <button class="ghost" @click="editing = null">Cancel</button>
          </div>
        </div>

        <form v-if="updating && updating.id === node.id" class="project-form" @submit.prevent="updateTools">
          <p class="small">Castle signs in over SSH and updates each tool the way it was installed. The password is used for sudo once and not kept.</p>
          <label>SSH user <input v-model="updating.user" autocomplete="off" spellcheck="false" placeholder="the user you sign in as" /></label>
          <label>SSH port <input v-model.number="updating.port" type="number" min="1" max="65535" /></label>
          <label class="wide">Password <input v-model="updating.password" type="password" autocomplete="off" placeholder="that user's password, for sudo" /></label>
          <p v-if="updating.busy" class="quiet small">{{ updating.step || 'Starting' }}…</p>
          <p v-if="updating.problem" class="problem small">{{ updating.problem }}</p>
          <ul v-if="updating.lines.length" class="small update-lines"><li v-for="line in updating.lines" :key="line">{{ line }}</li></ul>
          <div class="actions">
            <button type="submit" class="primary small-button" :disabled="updating.busy">{{ updating.lines.length ? 'Update again' : 'Update' }}</button>
            <button type="button" class="ghost small-button" :disabled="updating.busy" @click="updating = null">Close</button>
          </div>
        </form>

        <footer class="node-actions">
          <button class="ghost small-button" @click="ask(node)">Ask again</button>
          <button v-if="onLinux(answerOf(node))" class="ghost small-button" :disabled="updating?.busy" :title="`Update Claude Code, Codex and the other tools on ${node.name}`" @click="openUpdate(node)">Update tools</button>
          <button class="ghost small-button" @click="edit(node, 'rename')">Rename</button>
          <button class="ghost small-button" @click="edit(node, 'key')">New key</button>
          <button class="ghost small-button" :class="{ danger: removing === node.id }" :disabled="busy" @click="remove(node)">{{ removing === node.id ? 'Press again to remove' : 'Remove' }}</button>
        </footer>
      </article>
    </div>
    </template>
  </section>
</template>

<style scoped>
.command {
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100%;
  padding: 24px;
  overflow-y: auto;
}
.head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
}
.head-actions,
.actions,
.node-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}
h1 {
  margin: 0;
  letter-spacing: 0.12em;
}
h2 {
  margin: 0;
  font-size: 15px;
  letter-spacing: 0.04em;
}
h3 {
  margin: 14px 0 6px;
  font-size: 12px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--text-dim);
}
.quiet {
  margin: 4px 0 0;
  color: var(--text-dim);
}
.small {
  font-size: 12px;
}
.lone {
  margin-top: 24px;
}
.good {
  margin: 2px 0;
  color: var(--accent);
  font-weight: 600;
}
.problem {
  margin: 6px 0 0;
  color: #ff8a8a;
}
code {
  font-size: 12px;
}
.add .fields {
  display: grid;
  grid-template-columns: 1fr 2fr;
  gap: 10px;
  margin: 12px 0;
}
.add .wide {
  grid-column: span 1;
}
.ways {
  display: flex;
  gap: 6px;
  margin: 6px 0 10px;
}
.ways .on {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 25%, transparent);
}
label.check {
  flex-direction: row;
  align-items: center;
  gap: 8px;
}
label {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 12px;
  color: var(--text-dim);
}
input {
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--widget-background);
  color: var(--text);
}
/* Castle's room button, as AUTOMATIONS and CALENDAR draw it */
button:where(:not(.s-open)) {
  padding: 8px 14px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: none;
  color: var(--text);
  font: inherit;
  cursor: pointer;
}
button:where(:not(.s-open)):hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--accent) 45%, var(--line));
}
button:disabled {
  opacity: 0.45;
  cursor: default;
}
button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
button.primary {
  background: color-mix(in srgb, var(--accent) 25%, transparent);
}
.small-button {
  padding: 5px 12px;
  font-size: 12px;
}
button.danger {
  border-color: color-mix(in srgb, #ef9393 55%, var(--line));
  color: #ef9393;
}
.cards {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
  gap: 16px;
}
.node {
  display: flex;
  flex-direction: column;
}
.node-head {
  display: flex;
  align-items: center;
  gap: 10px;
}
.node-title {
  flex: 1;
  min-width: 0;
}
.node-title p {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: var(--text-dim);
  flex: none;
}
.dot.on {
  background: #4ade80;
  box-shadow: 0 0 8px #4ade80;
}
.dot.off {
  background: #ff8a8a;
}
.meters {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-top: 12px;
}
.meter {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 2px 8px;
  font-size: 12px;
}
.m-text {
  text-align: right;
  color: var(--text-dim);
}
.bar {
  grid-column: 1 / -1;
  height: 5px;
  border-radius: 3px;
  background: var(--line);
  overflow: hidden;
}
.bar span {
  display: block;
  height: 100%;
  background: var(--accent);
}
.bar span.high {
  background: #ff8a8a;
}
.sessions {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.sessions li {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
}
.s-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--text-dim);
  flex: none;
}
.sessions li.awake .s-dot {
  background: #4ade80;
}
.s-project {
  font-weight: 600;
}
.ask {
  margin-left: auto;
  color: var(--accent);
}
.edit {
  margin-top: 12px;
}
.tool {
  color: var(--text-dim);
}
.project {
  display: inline-flex;
  gap: 2px;
}
.project .remove {
  padding: 5px 8px;
}
.update-lines {
  margin: 4px 0;
  padding-left: 18px;
}
.memory-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.modes {
  display: grid;
  grid-template-columns: auto 1fr;
  align-items: center;
  gap: 6px 8px;
  margin-top: 8px;
}
.modes p {
  grid-column: 1 / -1;
  margin: 0;
}
.project-form {
  display: grid;
  gap: 8px;
  margin-top: 8px;
}
.project-form select {
  padding: 6px 8px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font: inherit;
}
.add-project {
  margin-top: 8px;
}
.projects {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.s-open {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 3px 6px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: inherit;
  text-align: left;
  cursor: pointer;
}
.s-open:hover {
  background: var(--hover);
}
.conversation {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 420px;
  padding: 14px;
}
.conv-head {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 10px;
}
.conv-body {
  position: relative;
  flex: 1;
  min-height: 0;
  display: flex;
}
.conv-body > * {
  flex: 1;
}
button.on {
  border-color: var(--accent);
  color: var(--accent);
}
.node-actions {
  margin-top: auto;
  padding-top: 14px;
}
.this-node .code {
  font-family: ui-monospace, monospace;
  letter-spacing: 0.08em;
}
.host-key {
  border: 1px solid var(--accent);
  border-radius: 10px;
  padding: 0.6rem 0.8rem;
  margin: 0.4rem 0;
}
.host-key .fp {
  font-family: ui-monospace, monospace;
  word-break: break-all;
}
</style>
