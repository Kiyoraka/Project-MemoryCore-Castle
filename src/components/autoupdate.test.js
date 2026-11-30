import { readFileSync } from 'node:fs'
import { describe, expect, it, vi } from 'vitest'
import { COUNTDOWN_MS, IDLE_MS, armed, createCountdown, mayUpdateByItself } from './autoupdate.js'

const ready = { available: '0.9.0', canInstall: true }
const NOW = 1_000_000_000
// everything open: on, ready, quiet for exactly the idle time
const open = (patch = {}) => ({ status: ready, on: true, failed: false, step: '', busy: false, quietSince: NOW - IDLE_MS, now: NOW, ...patch })
const flush = () => new Promise((r) => setTimeout(r, 0))

describe('update by itself: the gate', () => {
  it('opens when switched on, an update can install, it never failed, nothing is busy and Castle was left alone 10 minutes', () => {
    expect(mayUpdateByItself(open())).toBe(true)
  })

  it('stays off by default', () => {
    expect(mayUpdateByItself(open({ on: false }))).toBe(false)
    expect(mayUpdateByItself(open({ on: undefined }))).toBe(false)
  })

  it('needs an update that is ready', () => {
    expect(mayUpdateByItself(open({ status: null }))).toBe(false)
    expect(mayUpdateByItself(open({ status: { available: null, canInstall: true } }))).toBe(false)
  })

  it('leaves a member-built copy alone (it updates with git pull)', () => {
    expect(mayUpdateByItself(open({ status: { available: '0.9.0', canInstall: false } }))).toBe(false)
  })

  it('never tries again an update that failed before', () => {
    expect(mayUpdateByItself(open({ failed: true }))).toBe(false)
  })

  it('never starts a second time while an update is under way', () => {
    expect(mayUpdateByItself(open({ step: 'Downloading the update…' }))).toBe(false)
  })

  it('waits while anything is busy', () => {
    expect(mayUpdateByItself(open({ busy: true }))).toBe(false)
  })

  it('waits for 10 minutes without input or busy', () => {
    expect(mayUpdateByItself(open({ quietSince: NOW - IDLE_MS + 1 }))).toBe(false)
    expect(mayUpdateByItself(open({ quietSince: NOW - IDLE_MS - 60_000 }))).toBe(true)
    expect(IDLE_MS).toBe(10 * 60 * 1000)
  })

  it('after Not now, waits for input or busy and then a fresh 10 minutes', () => {
    const postponedAt = NOW - 1000
    // nothing happened since Not now: still postponed, however long ago the quiet began
    expect(mayUpdateByItself(open({ quietSince: NOW - 2 * IDLE_MS, postponedAt }))).toBe(false)
    // the member came back after Not now: a fresh 10 minutes from then
    expect(mayUpdateByItself(open({ quietSince: postponedAt + 1, postponedAt, now: postponedAt + 1 + IDLE_MS }))).toBe(true)
    expect(mayUpdateByItself(open({ quietSince: postponedAt + 1, postponedAt, now: postponedAt + IDLE_MS }))).toBe(false)
  })

  it('is armed only when on, official, ready and not failed', () => {
    expect(armed({ status: ready, on: true, failed: false })).toBe(true)
    expect(armed({ status: ready, on: false, failed: false })).toBe(false)
    expect(armed({ status: ready, on: true, failed: true })).toBe(false)
    expect(armed({ status: { ...ready, canInstall: false }, on: true })).toBe(false)
  })
})

describe('update by itself: the countdown', () => {
  function setup() {
    let t = NOW
    const install = vi.fn(async () => true)
    const countdown = createCountdown({ install, now: () => t })
    const input = (patch = {}) => ({ status: ready, on: true, failed: false, step: '', busy: false, quietSince: NOW - IDLE_MS, ...patch })
    return { countdown, install, input, advance: (ms) => (t += ms), at: () => t }
  }

  it('shows 60 seconds, then installs once', async () => {
    const { countdown, install, input, advance } = setup()
    expect(countdown.step(input())).toMatchObject({ counting: true, secondsLeft: 60 })
    advance(30_000)
    expect(countdown.step(input())).toMatchObject({ counting: true, secondsLeft: 30 })
    expect(install).not.toHaveBeenCalled()
    advance(COUNTDOWN_MS - 30_000)
    countdown.step(input())
    countdown.step(input())
    await flush()
    countdown.step(input())
    expect(install).toHaveBeenCalledTimes(1)
  })

  it('is cancelled by any input', async () => {
    const { countdown, install, input, advance, at } = setup()
    countdown.step(input())
    advance(20_000)
    // a key, click or wheel: the quiet starts over
    expect(countdown.step(input({ quietSince: at() }))).toMatchObject({ counting: false })
    advance(COUNTDOWN_MS)
    countdown.step(input({ quietSince: at() - COUNTDOWN_MS }))
    await flush()
    expect(install).not.toHaveBeenCalled()
  })

  it('is cancelled by anything busy', async () => {
    const { countdown, install, input, advance } = setup()
    countdown.step(input())
    advance(10_000)
    expect(countdown.step(input({ busy: true }))).toMatchObject({ counting: false })
    advance(COUNTDOWN_MS)
    await flush()
    expect(install).not.toHaveBeenCalled()
  })

  it('is cancelled when switched off', () => {
    const { countdown, input, advance } = setup()
    countdown.step(input())
    advance(1000)
    expect(countdown.step(input({ on: false }))).toMatchObject({ counting: false })
  })

  it('Not now postpones until after the next input or busy, then a fresh 10 minutes', async () => {
    const { countdown, install, input, advance, at } = setup()
    countdown.step(input())
    advance(5000)
    expect(countdown.notNow()).toMatchObject({ counting: false })
    // away for an hour with nothing happening: still no countdown
    advance(60 * 60 * 1000)
    expect(countdown.step(input())).toMatchObject({ counting: false })
    // the member comes back (input), then leaves for 10 minutes: the countdown comes again
    const back = at()
    advance(IDLE_MS - 1000)
    expect(countdown.step(input({ quietSince: back }))).toMatchObject({ counting: false })
    advance(1000)
    expect(countdown.step(input({ quietSince: back }))).toMatchObject({ counting: true, secondsLeft: 60 })
    await flush()
    expect(install).not.toHaveBeenCalled()
  })

  it('starts the wait over when the last look finds Castle busy after all', async () => {
    let t = NOW
    const install = vi.fn(async () => false)
    const countdown = createCountdown({ install, now: () => t })
    const input = { status: ready, on: true, failed: false, step: '', busy: false, quietSince: NOW - IDLE_MS }
    countdown.step(input)
    t += COUNTDOWN_MS
    countdown.step(input)
    await flush()
    expect(install).toHaveBeenCalledTimes(1)
    expect(countdown.view()).toMatchObject({ counting: false, installing: false })
  })
})

describe('update by itself never types into a session', () => {
  const read = (name) => readFileSync(new URL(name, import.meta.url), 'utf8')

  it('sends no keystrokes and asks for no diary save', () => {
    for (const file of ['./UpdateChip.vue', './autoupdate.js', './busy.js']) {
      const source = read(file)
      expect(source).not.toMatch(/terminalWrite|typeLine|writeToSession|diaryStamp/)
      expect(source.toLowerCase()).not.toContain("'save diary'")
    }
  })

  it('the countdown only ever calls install', async () => {
    let t = NOW
    const install = vi.fn(async () => true)
    const countdown = createCountdown({ install, now: () => t })
    const input = { status: ready, on: true, failed: false, step: '', busy: false, quietSince: NOW - IDLE_MS }
    countdown.step(input)
    t += COUNTDOWN_MS
    countdown.step(input)
    await flush()
    expect(install).toHaveBeenCalledWith()
  })
})
