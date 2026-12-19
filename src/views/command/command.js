// COMMAND: the member's other computers that run a node. Pure helpers for the room's cards, so they
// can be tested: what a node said about itself, put into the few lines a card shows.

// The chat room name of a conversation on a node ('node:<node id>:<session id>'), and back.
export function nodeRoom(node, session) {
  return `node:${node}:${session}`
}
export function nodeRoomOf(room) {
  const match = /^node:([0-9a-z]{1,32}):([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})$/.exec(typeof room === 'string' ? room : '')
  return match ? { node: match[1], session: match[2] } : null
}

// A tool's name as people know it (the node names it as Castle does: claude, codex, gemini, grok).
const TOOLS = { claude: 'Claude Code', codex: 'Codex', gemini: 'Antigravity', grok: 'Grok' }
// One line on her memory on a node, from its /memory/status. Pure.
export function memoryLine(status) {
  if (!status) return ''
  const counts = status.counts || {}
  const files = counts.file || 0
  const sections = counts['session-section'] || 0
  const waiting = status.outboxPending || 0
  // what she saved there counts too, so only the import itself says it was sent
  if (!status.lastImportUtc) return waiting ? `Not sent yet · ${waiting} note${waiting === 1 ? '' : 's'} waiting to come home` : 'Not sent yet'
  const parts = [`Sent ${when(status.lastImportUtc)}`, `${files} file${files === 1 ? '' : 's'}`, `${sections} section${sections === 1 ? '' : 's'}`]
  if (waiting) parts.push(`${waiting} note${waiting === 1 ? '' : 's'} waiting to come home`)
  return parts.join(' · ')
}

// The node runs on Linux, by its /status runtime ("Rust (x86_64-linux)") in the card's answer. Pure.
export function onLinux(answer) {
  return /linux/i.test(answer?.status?.runtime || '')
}

// One line per tool after an update. Pure.
export function updateLines(tools) {
  if (!Array.isArray(tools) || !tools.length) return ['No tool Castle knows was found on that computer.']
  return tools.map((t) => {
    const name = toolLabel(t.tool)
    if (t.before && t.after && t.before !== t.after) return `${name}: ${t.before} → ${t.after}`
    if (/^(apt|npm) /.test(t.how) && !/could not/.test(t.how)) return `${name}: ${t.after || t.before} (already the newest)`
    return `${name}: ${t.after || t.before}, ${t.how}`
  })
}

export function toolLabel(cli) {
  return TOOLS[cli] ?? (cli ? String(cli) : '')
}

// Bytes as a short size: 512 B, 3.4 MB, 2.75 GB.
export function size(bytes) {
  if (!Number.isFinite(bytes) || bytes < 0) return ''
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  let value = bytes
  let unit = 0
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024
    unit += 1
  }
  return unit === 0 ? `${value} B` : `${value.toFixed(value < 10 ? 2 : 1)} ${units[unit]}`
}

// A share as a whole percent, 0 to 100; null when it cannot be worked out.
export function share(used, total) {
  if (!Number.isFinite(used) || !Number.isFinite(total) || total <= 0) return null
  return Math.max(0, Math.min(100, Math.round((used / total) * 100)))
}

// A running time in words: 3 min, 5 h 12 min, 2 d 4 h.
export function duration(seconds) {
  if (!Number.isFinite(seconds) || seconds < 0) return ''
  const minutes = Math.floor(seconds / 60)
  if (minutes < 60) return `${minutes} min`
  const hours = Math.floor(minutes / 60)
  if (hours < 24) return `${hours} h ${minutes % 60} min`
  return `${Math.floor(hours / 24)} d ${hours % 24} h`
}

// The meters a card shows from a node's /vitals answer (an older node has none: []).
export function meters(vitals) {
  if (!vitals || typeof vitals !== 'object') return []
  const out = []
  if (Number.isFinite(vitals.cpuPercent)) out.push({ label: 'Processor', percent: Math.round(vitals.cpuPercent), text: `${Math.round(vitals.cpuPercent)}% · ${vitals.cores} cores` })
  const memory = share(vitals.memoryUsedBytes, vitals.memoryTotalBytes)
  if (memory !== null) out.push({ label: 'Memory', percent: memory, text: `${size(vitals.memoryUsedBytes)} of ${size(vitals.memoryTotalBytes)}` })
  const disk = vitals.disk && share(vitals.disk.totalBytes - vitals.disk.freeBytes, vitals.disk.totalBytes)
  if (disk !== null && disk !== undefined) out.push({ label: 'Disk', percent: disk, text: `${size(vitals.disk.freeBytes)} free of ${size(vitals.disk.totalBytes)}` })
  return out
}

// What a card says about a node's hardware: one line of what it is, one of what it is good for
// (an older node has no /hardware: null).
export function hardwareLines(hardware) {
  if (!hardware || typeof hardware !== 'object') return null
  const cards = (Array.isArray(hardware.gpus) ? hardware.gpus : [])
    .map((g) => (Number.isFinite(g.vramBytes) ? `${g.name} ${size(g.vramBytes)}` : g.name))
  const what = [hardware.processor, Number.isFinite(hardware.memoryTotalBytes) && hardware.memoryTotalBytes > 0 ? `${size(hardware.memoryTotalBytes)} memory` : '', ...cards]
    .filter(Boolean)
    .join(' · ')
  return { what, goodFor: typeof hardware.goodFor === 'string' ? hardware.goodFor : '' }
}

// A meter turns to the warning colour from here.
export const HIGH = 85

// The conversations newest first, the running ones before the ended ones.
export function sortedSessions(sessions) {
  if (!Array.isArray(sessions)) return []
  return [...sessions].sort((a, b) => Number(Boolean(b.running)) - Number(Boolean(a.running)) || String(b.startedAtUtc).localeCompare(String(a.startedAtUtc)))
}

// One line under a node's name: what it runs and how many conversations are awake.
export function summary(answer) {
  const status = answer?.status
  if (!status) return ''
  const running = Number(status.sessionsRunning) || 0
  const runtime = status.runtime ? ` · ${status.runtime}` : ''
  return `node ${status.version ?? '?'}${runtime} · ${running === 0 ? 'no conversation awake' : running === 1 ? '1 conversation awake' : `${running} conversations awake`}`
}

// A conversation's time in the member's own clock, short: "14:07" today, "16 Dec 14:07" before.
export function when(iso, now = new Date()) {
  const at = new Date(iso)
  if (Number.isNaN(at.getTime())) return ''
  const time = at.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
  return at.toDateString() === now.toDateString() ? time : `${at.getDate()} ${at.toLocaleString('en', { month: 'short' })} ${time}`
}

// What the add form may send, or the first thing missing (the backend checks again).
// What is missing before a setup over SSH can start, in words; '' when it can.
export function setupProblem({ name, address, user, port }) {
  if (!String(name ?? '').trim()) return 'Give the node a name.'
  const host = String(address ?? '').trim()
  if (!host || host.startsWith('-') || !/^[A-Za-z0-9.:-]+$/.test(host)) return "The computer's address, such as my-server or 100.64.0.7."
  const who = String(user ?? '').trim()
  if (!who || who.startsWith('-') || !/^[A-Za-z0-9._-]+$/.test(who)) return 'The user Castle signs in as over SSH on that computer.'
  const p = Number(port)
  if (!Number.isInteger(p) || p < 1 || p > 65535) return 'The SSH port, usually 22.'
  return ''
}

/** The ways a node is added, in the order the form shows them. */
// The line under "This computer is a node". Pure.
export function thisNodeLine(state) {
  if (!state) return ''
  if (!state.supported) return 'Only a Windows computer can be a node from Castle for now. Set up a Linux computer with Add a node.'
  if (state.on && state.running) return 'Your other Castles can open conversations here while this Castle is open. It stops when Castle closes.'
  if (state.on) return 'Starting the node…'
  if (!state.program?.released && !state.program?.local) return "The Castle node isn't released yet, so this computer cannot be a node."
  return 'Off. Turn it on and Castle runs a node on this computer while Castle is open; nothing starts with Windows.'
}

export const ADD_WAYS = [
  { id: 'setup', label: 'Set it up for me' },
  { id: 'code', label: 'I have a pairing code' },
  { id: 'key', label: 'It is set up already' },
]

/** What is missing from the pairing form, or '' when it can be sent. */
export function pairProblem({ name, url, code }) {
  if (!String(name ?? '').trim()) return 'Give the node a name.'
  if (!/^https?:\/\/[^/\s?#@]+\/?$/.test(String(url ?? '').trim())) return "The node's address, such as http://100.64.0.1:5188."
  if (String(code ?? '').replace(/[\s-]/g, '').length !== 8) return 'The pairing code the node showed: 8 letters and digits.'
  return ''
}

/** The quiet line after a pairing. */
export function pairedNotice(name, approver) {
  return approver
    ? `${name} is paired. This Castle is its main Castle: it may add projects there.`
    : `${name} is paired as a plain Castle: that node has a main Castle already, which can make this one an approver.`
}

export function addProblem({ name, url, key }) {
  if (!String(name ?? '').trim()) return 'Give the node a name.'
  if (!/^https?:\/\/[^/\s?#@]+\/?$/.test(String(url ?? '').trim())) return "The node's address, such as http://100.64.0.1:5187."
  if (String(key ?? '').trim().length < 16) return 'Paste the key the node gave.'
  return ''
}
