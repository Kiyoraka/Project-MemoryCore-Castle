import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  ANSWER_WAIT_MS,
  attachWindow,
  automationsBusy,
  awaitingAnswer,
  busyFlags,
  busyNow,
  busyTimes,
  chatBusyKey,
  combineBusy,
  devFlag,
  heldBusy,
  imagesBusy,
  quietSince,
  reportBusy,
  switchBusy,
  watchBackground,
  restingWords,
} from './busy.js'

const NOW = Date.parse('2026-12-01T10:00:00Z')
const iso = (ms) => new Date(ms).toISOString()

afterEach(() => {
  for (const key of Object.keys(busyFlags)) delete busyFlags[key]
  vi.useRealTimers()
})

describe('a message sent and not yet answered', () => {
  const member = (patch = {}) => ({ role: 'member', text: 'hi', at: iso(NOW - 1000), ...patch })

  it('counts while the newest entry is the member’s own', () => {
    expect(awaitingAnswer([member()], { now: NOW })).toBe(true)
    expect(awaitingAnswer([member({ state: 'sending', local: true })], { now: NOW })).toBe(true)
    expect(awaitingAnswer([member({ state: 'queued' })], { now: NOW })).toBe(true)
  })

  it('ends once the companion answers or works', () => {
    expect(awaitingAnswer([member(), { role: 'companion', text: 'hello' }], { now: NOW })).toBe(false)
    expect(awaitingAnswer([member(), { role: 'work', text: 'Read' }], { now: NOW })).toBe(false)
  })

  it('looks past the plan and peer markers', () => {
    expect(awaitingAnswer([member(), { role: 'peer' }, { role: 'plan-file' }], { now: NOW })).toBe(true)
  })

  it('a message marked Not sent does not count', () => {
    expect(awaitingAnswer([member({ notSent: true })], { now: NOW })).toBe(false)
  })

  it('only while the session runs, and not forever', () => {
    expect(awaitingAnswer([member()], { now: NOW, running: false })).toBe(false)
    expect(awaitingAnswer([member({ at: iso(NOW - ANSWER_WAIT_MS - 1) })], { now: NOW })).toBe(false)
  })

  it('messages waiting in the queue count', () => {
    expect(awaitingAnswer([{ role: 'companion', text: 'ok' }], { now: NOW, pending: 2 })).toBe(true)
  })

  it('an empty chat waits for nothing', () => {
    expect(awaitingAnswer([], { now: NOW })).toBe(false)
    expect(awaitingAnswer(undefined, { now: NOW })).toBe(false)
  })
})

describe('a chat while Castle is hidden', () => {
  it('stays busy until it is seen again', () => {
    expect(heldBusy({ on: false, was: true, visible: false })).toBe(true)
    expect(heldBusy({ on: false, was: true, visible: true })).toBe(false)
    expect(heldBusy({ on: false, was: false, visible: false })).toBe(false)
    expect(heldBusy({ on: true, was: false, visible: false })).toBe(true)
  })
})

describe('the sources Castle asks about', () => {
  it('pictures queued or drawing (ComfyUI or not)', () => {
    expect(imagesBusy([{ phase: 'completed' }, { phase: 'working' }])).toBe(true)
    expect(imagesBusy([{ phase: 'queued' }])).toBe(true)
    expect(imagesBusy([{ phase: 'switching' }])).toBe(true)
    expect(imagesBusy([{ phase: 'completed' }, { phase: 'failed' }, { phase: 'prompt-saved' }])).toBe(false)
    expect(imagesBusy(null)).toBe(false)
  })

  it('an automation run or its delivery still going', () => {
    expect(automationsBusy({ jobs: [{ lastStatus: 'ok' }, { lastStatus: 'running' }] })).toBe(true)
    expect(automationsBusy({ jobs: [{ lastStatus: 'delivery_sending' }] })).toBe(true)
    expect(automationsBusy({ jobs: [{ lastStatus: 'ok' }, { lastStatus: 'failed' }, { lastStatus: null }] })).toBe(false)
    expect(automationsBusy(null)).toBe(false)
  })

  it('a provider switch', () => {
    expect(switchBusy({ phase: 'switching' })).toBe(true)
    expect(switchBusy({ phase: 'done' })).toBe(false)
    expect(switchBusy(null)).toBe(false)
  })
})

describe('busy sources combined', () => {
  it('is busy when any flag is on, and says which', () => {
    expect(combineBusy({})).toEqual({ busy: false, reasons: [] })
    expect(combineBusy({ 'chat:main:1': false, sweep: true, images: true })).toEqual({ busy: true, reasons: ['images', 'sweep'] })
  })

  it('every source reports into one place', () => {
    const main = chatBusyKey()
    const dev = chatBusyKey('dev:2')
    expect(main).toMatch(/^chat:main:\d+$/)
    expect(dev).toMatch(/^chat:dev:2:\d+$/)
    expect(main).not.toBe(chatBusyKey())
    reportBusy(main, true)
    reportBusy('sweep', true)
    expect(busyNow()).toEqual({ busy: true, reasons: [main, 'sweep'].sort() })
    reportBusy(main, false)
    reportBusy('sweep', false)
    expect(busyNow().busy).toBe(false)
  })

  it('a source that ends starts the quiet over; one that was never busy does not', () => {
    busyTimes.lastBusy = 0
    reportBusy('images', false, NOW)
    expect(busyTimes.lastBusy).toBe(0)
    reportBusy('images', true, NOW)
    reportBusy('images', false, NOW + 5000)
    expect(busyTimes.lastBusy).toBe(NOW + 5000)
  })

  it('quiet since: now while busy, else the later of input and the last busy', () => {
    expect(quietSince({ busy: true, lastInput: 1, lastBusy: 2, now: NOW })).toBe(NOW)
    expect(quietSince({ busy: false, lastInput: 100, lastBusy: 50, now: NOW })).toBe(100)
    expect(quietSince({ busy: false, lastInput: 100, lastBusy: 500, now: NOW })).toBe(500)
  })
})

describe('the window: input and DEV tabs', () => {
  it('a key, click or wheel anywhere is input', () => {
    const target = new EventTarget()
    const stop = attachWindow(target)
    for (const name of ['keydown', 'pointerdown', 'wheel']) {
      busyTimes.lastInput = 0
      target.dispatchEvent(new Event(name))
      expect(busyTimes.lastInput).toBeGreaterThan(0)
    }
    stop()
    busyTimes.lastInput = 0
    target.dispatchEvent(new Event('keydown'))
    expect(busyTimes.lastInput).toBe(0)
  })

  it('a DEV tab says it is busy with castle-dev-busy', () => {
    const target = new EventTarget()
    const stop = attachWindow(target)
    target.dispatchEvent(new CustomEvent('castle-dev-busy', { detail: { slot: 3, busy: true } }))
    target.dispatchEvent(new CustomEvent('castle-dev-busy', { detail: { slot: 3, busy: true, what: 'run' } }))
    expect(busyNow().reasons).toEqual(['dev:3:run', 'dev:3:tab'])
    target.dispatchEvent(new CustomEvent('castle-dev-busy', { detail: { slot: 3, busy: false } }))
    expect(busyNow().reasons).toEqual(['dev:3:run'])
    target.dispatchEvent(new CustomEvent('castle-dev-busy', { detail: { slot: 3, busy: false, what: 'run' } }))
    expect(busyNow().busy).toBe(false)
    stop()
  })

  it('an event without a slot is ignored', () => {
    expect(devFlag({ busy: true })).toBeNull()
    expect(devFlag(null)).toBeNull()
    expect(devFlag({ slot: 0, busy: 1 })).toEqual({ key: 'dev:0:tab', on: true })
  })
})

describe('the background read', () => {
  it('reads pictures, automations and a provider switch, again every 30 s, and clears them when stopped', async () => {
    vi.useFakeTimers()
    let drawing = true
    const watch = watchBackground({
      images: async () => (drawing ? [{ phase: 'working' }] : []),
      automations: async () => ({ jobs: [{ lastStatus: 'ok' }] }),
      providerSwitch: async () => ({ phase: 'done' }),
    })
    await vi.advanceTimersByTimeAsync(0)
    expect(busyNow().reasons).toEqual(['images'])
    drawing = false
    await vi.advanceTimersByTimeAsync(30_000)
    expect(busyNow().busy).toBe(false)
    drawing = true
    await watch.refresh()
    expect(busyNow().reasons).toEqual(['images'])
    watch.stop()
    expect(busyNow().busy).toBe(false)
  })

  it('a file coming down is busy until it is done, paused or failed', async () => {
    let state = 'running'
    const watch = watchBackground({ downloads: async () => [{ state: 'done' }, { state }] })
    for (const at of ['running', 'queued', 'native']) {
      state = at
      await watch.refresh()
      expect(busyNow().reasons).toEqual(['downloads'])
    }
    for (const at of ['done', 'paused', 'failed', 'removed']) {
      state = at
      await watch.refresh()
      expect(busyNow().busy).toBe(false)
    }
    watch.stop()
  })

  it('a brain at work is busy, asked again right before the restart', async () => {
    let working = false
    const watch = watchBackground({ brains: async () => working })
    await watch.refresh()
    expect(busyNow().busy).toBe(false)
    working = true
    await watch.refresh()
    expect(busyNow().reasons).toEqual(['brains'])
    watch.stop()
    expect(busyNow().busy).toBe(false)
  })

  it('a reader that fails counts as not busy', async () => {
    const report = vi.fn()
    const watch = watchBackground({ automations: async () => { throw new Error('no database') } }, { report })
    await watch.refresh()
    expect(report).toHaveBeenCalledWith('automations', false)
    watch.stop()
  })
})

describe('restingWords', () => {
  const at = (s) => new Date(1000000 + s * 1000).toISOString()
  const words = { id: 'a', role: 'companion', text: 'Done.', at: at(5) }
  it('marks each new answer, and nothing while a tool step or the member came after it', () => {
    expect(restingWords([words], 1000000)).not.toBe('')
    expect(restingWords([words, { ...words, id: 'b', at: at(9) }], 1000000)).not.toBe(restingWords([words], 1000000))
    expect(restingWords([words, { id: 'w', role: 'work', at: at(6) }], 1000000)).toBe('')
    expect(restingWords([words, { id: 'm', role: 'member', at: at(6) }], 1000000)).toBe('')
  })
  it('never counts words from before Castle opened, or without a time', () => {
    expect(restingWords([words], 1000000 + 60000)).toBe('')
    expect(restingWords([{ ...words, at: undefined }], 0)).toBe('')
    expect(restingWords([])).toBe('')
  })
})
