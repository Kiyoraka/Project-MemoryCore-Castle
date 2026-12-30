import { describe, expect, it, vi } from 'vitest'
import { IDLE_MS } from '../autoupdate.js'
import { SETTINGS_DEFAULTS } from '../settings/settingsDefaults.js'
import { ENOUGH_WAITING, anythingRuns, createNight, nightDue, nightOf } from './night.js'

const at = (hour, minute = 0, day = 30) => new Date(2026, 11, day, hour, minute)
const quiet = (now) => now.getTime() - IDLE_MS
const open = (patch = {}) => ({ on: true, now: at(4), last: '', busy: false, quietSince: quiet(at(4)), ...patch })

describe('Dream at night: when it may begin', () => {
  it('is off until the member turns it on', () => {
    expect(SETTINGS_DEFAULTS.dreamAtNight).toBe(false)
    expect(nightDue(open({ on: false }))).toBe(false)
    expect(nightDue(open({ on: undefined }))).toBe(false)
    expect(nightDue(open())).toBe(true)
  })

  it('keeps to the hours from 3 until 6', () => {
    const due = (now) => nightDue(open({ now, quietSince: quiet(now) }))
    expect([at(2, 59), at(3), at(5, 59), at(6), at(15)].map(due)).toEqual([false, true, true, false, false])
  })

  it('dreams once a night, and again the next', () => {
    expect(nightDue(open({ last: nightOf(at(3)) }))).toBe(false)
    expect(nightDue(open({ last: nightOf(at(3, 0, 29)) }))).toBe(true)
  })

  it('waits while anything is busy or Castle was touched in the last ten minutes', () => {
    expect(nightDue(open({ busy: true }))).toBe(false)
    expect(nightDue(open({ quietSince: quiet(at(4)) + 1 }))).toBe(false)
  })
})

describe('Dream at night: the watch', () => {
  function watch({ on = true, runs = false, waiting = 0, dream = async () => {} } = {}) {
    const state = { on, last: '', busy: false, quietSince: 0 }
    const deps = {
      state: () => state,
      runs: vi.fn(async () => runs),
      waiting: vi.fn(async () => waiting),
      keep: vi.fn((night) => (state.last = night)),
      dream: vi.fn(dream),
      clock: () => at(4),
    }
    return { ...deps, castle: state, tick: createNight(deps) }
  }

  it('dreams once, however often it looks', async () => {
    const w = watch()
    expect(await w.tick()).toBe(true)
    expect(await w.tick()).toBe(false)
    expect(w.dream).toHaveBeenCalledTimes(1)
    expect(w.keep).toHaveBeenCalledWith('2026-12-30')
  })

  it('never asks or dreams while it is off', async () => {
    const w = watch({ on: false })
    await w.tick()
    expect(w.runs).not.toHaveBeenCalled()
    expect(w.dream).not.toHaveBeenCalled()
  })

  it('spends nothing while something runs or enough changes wait', async () => {
    for (const w of [watch({ runs: true }), watch({ waiting: ENOUGH_WAITING })]) {
      expect(await w.tick()).toBe(false)
      expect(w.dream).not.toHaveBeenCalled()
      expect(w.keep).not.toHaveBeenCalled()
    }
  })

  it('stops when something begins while it was asking', async () => {
    const w = watch()
    w.waiting.mockImplementation(async () => {
      w.castle.busy = true
      return 0
    })
    expect(await w.tick()).toBe(false)
    expect(w.dream).not.toHaveBeenCalled()
  })

  it('does not try a failed dream again the same night', async () => {
    const w = watch({ dream: async () => { throw new Error('the plan is spent') } })
    await w.tick()
    await w.tick()
    expect(w.dream).toHaveBeenCalledTimes(1)
  })

  it('keeps the night when the memory database does not answer', async () => {
    const w = watch()
    w.waiting.mockRejectedValueOnce('asleep')
    expect(await w.tick()).toBe(false)
    expect(w.keep).not.toHaveBeenCalled()
    expect(await w.tick()).toBe(true)
  })
})

describe('Dream at night: what runs in the background', () => {
  it('asks each source, as Update by itself does', async () => {
    expect(await anythingRuns({ images: async () => [], automations: async () => ({ jobs: [] }) })).toBe(false)
    expect(await anythingRuns({ images: async () => [{ phase: 'working' }] })).toBe(true)
    expect(await anythingRuns({ brains: async () => true })).toBe(true)
  })
})
