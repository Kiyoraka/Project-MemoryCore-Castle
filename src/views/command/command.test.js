import { describe, expect, it } from 'vitest'
import { ADD_WAYS, addProblem, pairProblem, pairedNotice, duration, hardwareLines, memoryLine, meters, onLinux, updateLines, nodeRoom, nodeRoomOf, setupProblem, share, size, sortedSessions, summary, toolLabel, when, thisNodeLine } from './command.js'

describe('COMMAND card helpers', () => {
  it('offers three ways to add a node and checks the pairing form', () => {
    expect(ADD_WAYS.map((w) => w.id)).toEqual(['setup', 'code', 'key'])
    const good = { name: 'Laptop', url: 'http://100.64.0.7:5188', code: 'k7mq-42xz' }
    expect(pairProblem(good)).toBe('')
    expect(pairProblem({ ...good, code: 'K7MQ 42XZ' })).toBe('')
    expect(pairProblem({ ...good, name: '' })).toMatch(/name/)
    expect(pairProblem({ ...good, url: '100.64.0.7:5188' })).toMatch(/address/)
    expect(pairProblem({ ...good, code: 'K7MQ-42X' })).toMatch(/8 letters/)
    expect(pairedNotice('Laptop', true)).toMatch(/main Castle/)
    expect(pairedNotice('Laptop', false)).toMatch(/plain Castle/)
  })


  it('asks for what a setup over SSH needs, plainly', () => {
    const good = { name: 'Home server', address: 'my-server', user: 'ash', port: 22 }
    expect(setupProblem(good)).toBe('')
    expect(setupProblem({ ...good, address: '100.64.0.7' })).toBe('')
    expect(setupProblem({ ...good, name: ' ' })).toMatch(/name/)
    expect(setupProblem({ ...good, address: '-oProxyCommand=x' })).toMatch(/address/)
    expect(setupProblem({ ...good, address: 'a b' })).toMatch(/address/)
    expect(setupProblem({ ...good, user: '' })).toMatch(/user/)
    expect(setupProblem({ ...good, port: 70000 })).toMatch(/port/)
  })

  it('names each tool as people know it', () => {
    expect(['claude', 'codex', 'gemini', 'grok'].map(toolLabel)).toEqual(['Claude Code', 'Codex', 'Antigravity', 'Grok'])
    expect(toolLabel('cursor')).toBe('cursor')
    expect(toolLabel(undefined)).toBe('')
  })

  it('names a node conversation\'s chat room and reads it back, and nothing else', () => {
    const id = '537ce535-3afa-4663-8482-40f8b423500e'
    expect(nodeRoomOf(nodeRoom('a1b2c3d4e5f60718', id))).toEqual({ node: 'a1b2c3d4e5f60718', session: id })
    for (const room of [undefined, '', 'story', 'dev:3', 'node:a1:nope', `node:A B:${id}`, `node:a1:${id}/x`]) expect(nodeRoomOf(room)).toBe(null)
  })

  it('says sizes, shares and durations shortly', () => {
    expect(size(512)).toBe('512 B')
    expect(size(3.5 * 1024 * 1024)).toBe('3.50 MB')
    expect(size(2.75 * 1024 ** 3)).toBe('2.75 GB')
    expect(size(-1)).toBe('')
    expect(share(395, 2816)).toBe(14)
    expect(share(1, 0)).toBe(null)
    expect(duration(59)).toBe('0 min')
    expect(duration(5 * 3600 + 12 * 60)).toBe('5 h 12 min')
    expect(duration(2 * 86400 + 4 * 3600)).toBe('2 d 4 h')
  })

  it('reads what a machine is and what it is good for, and nothing from an older node', () => {
    const got = hardwareLines({
      processor: 'AMD Ryzen 5 5600X', memoryTotalBytes: 32 * 1024 ** 3,
      gpus: [{ name: 'NVIDIA GeForce RTX 3060', vramBytes: 12 * 1024 ** 3 }, { name: 'Intel HD Graphics', vramBytes: null }],
      goodFor: 'Local pictures',
    })
    expect(got.what).toBe('AMD Ryzen 5 5600X · 32.0 GB memory · NVIDIA GeForce RTX 3060 12.0 GB · Intel HD Graphics')
    expect(got.goodFor).toBe('Local pictures')
    expect(hardwareLines(null)).toBe(null)
    expect(hardwareLines({ gpus: 'x' })).toEqual({ what: '', goodFor: '' })
  })

  it('reads the meters from /vitals, and none from an older node', () => {
    const v = { cpuPercent: 2.4, cores: 2, memoryUsedBytes: 395 * 1024 ** 2, memoryTotalBytes: 2.75 * 1024 ** 3, disk: { freeBytes: 5.7 * 1024 ** 3, totalBytes: 15.6 * 1024 ** 3 } }
    const m = meters(v)
    expect(m.map((x) => x.label)).toEqual(['Processor', 'Memory', 'Disk'])
    expect(m[0].text).toBe('2% · 2 cores')
    expect(m[2].percent).toBe(63)
    expect(meters(null)).toEqual([])
    expect(meters({ cores: 2 })).toEqual([])
  })

  it('puts awake conversations first, then newest', () => {
    const s = [
      { id: 'a', running: false, startedAtUtc: '2026-12-17T03:00:00Z' },
      { id: 'b', running: true, startedAtUtc: '2026-12-16T03:00:00Z' },
      { id: 'c', running: false, startedAtUtc: '2026-12-17T05:00:00Z' },
    ]
    expect(sortedSessions(s).map((x) => x.id)).toEqual(['b', 'c', 'a'])
    expect(sortedSessions(null)).toEqual([])
  })

  it('summarises a node in one line', () => {
    expect(summary({ status: { version: '0.1.0', runtime: 'Rust (x86_64-linux)', sessionsRunning: 1 } })).toBe('node 0.1.0 · Rust (x86_64-linux) · 1 conversation awake')
    expect(summary({ status: { version: '0.1.0', sessionsRunning: 0 } })).toBe('node 0.1.0 · no conversation awake')
    expect(summary(null)).toBe('')
  })

  it('says a time shortly, with the day when it is not today', () => {
    const now = new Date(2026, 11, 17, 15, 0)
    expect(when(new Date(2026, 11, 17, 14, 7).toISOString(), now)).toMatch(/07/)
    expect(when(new Date(2026, 11, 16, 14, 7).toISOString(), now)).toMatch(/^16 Dec /)
    expect(when('nope', now)).toBe('')
  })

  it('names the first thing the add form is missing', () => {
    expect(addProblem({ name: '', url: 'http://a:1', key: 'k'.repeat(43) })).toMatch(/name/)
    expect(addProblem({ name: 'Home server', url: 'a:1', key: 'k'.repeat(43) })).toMatch(/address/)
    expect(addProblem({ name: 'Home server', url: 'http://a:1/path', key: 'k'.repeat(43) })).toMatch(/address/)
    expect(addProblem({ name: 'Home server', url: 'http://100.64.0.7:5187', key: 'short' })).toMatch(/key/)
    expect(addProblem({ name: 'Home server', url: 'http://100.64.0.7:5187/', key: 'k'.repeat(43) })).toBe('')
  })
})

describe('memoryLine', () => {
  it('says what her memory there is', () => {
    expect(memoryLine(null)).toBe('')
    expect(memoryLine({ counts: { file: 0 }, outboxPending: 0 })).toBe('Not sent yet')
    expect(memoryLine({ counts: {}, outboxPending: 1 })).toBe('Not sent yet · 1 note waiting to come home')
    expect(memoryLine({ counts: { file: 1 }, outboxPending: 1 })).toBe('Not sent yet · 1 note waiting to come home')
    const line = memoryLine({ lastImportUtc: new Date().toISOString(), counts: { file: 3, 'session-section': 1 }, outboxPending: 2 })
    expect(line).toMatch(/^Sent .* · 3 files · 1 section · 2 notes waiting to come home$/)
  })
})

describe('update tools', () => {
  it('shows only on Linux and says each tool plainly', () => {
    expect(onLinux({ status: { runtime: 'Rust (x86_64-linux)' } })).toBe(true)
    expect(onLinux({ status: { runtime: 'Rust (x86_64-windows)' } })).toBe(false)
    expect(onLinux(null)).toBe(false)
    expect(updateLines([])).toEqual(['No tool Castle knows was found on that computer.'])
    expect(updateLines([
      { tool: 'claude', before: '2.1.329 (Claude Code)', after: '2.1.350 (Claude Code)', how: 'apt claude-code' },
      { tool: 'codex', before: 'codex 0.9', after: 'codex 0.9', how: 'npm @openai/codex' },
      { tool: 'grok', before: 'grok 1', after: 'grok 1', how: 'installed by its own installer: it updates itself' },
    ])).toEqual([
      'Claude Code: 2.1.329 (Claude Code) → 2.1.350 (Claude Code)',
      'Codex: codex 0.9 (already the newest)',
      'Grok: grok 1, installed by its own installer: it updates itself',
    ])
  })
})

describe('this computer is a node', () => {
  it('says what the switch does, and why it cannot be used', () => {
    expect(thisNodeLine(null)).toBe('')
    expect(thisNodeLine({ supported: false })).toMatch(/Only a Windows computer/)
    expect(thisNodeLine({ supported: true, on: true, running: true })).toMatch(/stops when Castle closes/)
    expect(thisNodeLine({ supported: true, on: true, running: false })).toMatch(/Starting/)
    expect(thisNodeLine({ supported: true, on: false, program: { released: false, local: false } })).toMatch(/isn't released yet/)
    expect(thisNodeLine({ supported: true, on: false, program: { released: true } })).toMatch(/nothing starts with Windows/)
  })
})
