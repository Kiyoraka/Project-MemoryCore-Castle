import { beforeEach, describe, expect, it, vi } from 'vitest'

vi.mock('../../api/castle.js', () => ({
  automationList: vi.fn(),
  brainBusy: vi.fn(),
  downloadsList: vi.fn(),
  dreamAccept: vi.fn(async () => {}),
  dreamChanges: vi.fn(async () => []),
  dreamDismiss: vi.fn(async () => {}),
  dreamNow: vi.fn(async () => []),
  dreamUndo: vi.fn(async () => {}),
  dreamWaiting: vi.fn(async () => ({ count: 0, titles: [] })),
  getSettings: vi.fn(async () => ({ settings: { theme: 'a' } })),
  imageJobs: vi.fn(),
  providerSwitchStatus: vi.fn(),
  saveSettings: vi.fn(async (settings) => ({ settings })),
}))

import { dreamAccept, dreamChanges, dreamDismiss, dreamNow, dreamUndo, dreamWaiting, saveSettings } from '../../api/castle.js'
import { busyNow, busyTimes, reportBusy } from '../busy.js'
import { useDreams } from './useDreams.js'

const d = useDreams()
beforeEach(() => vi.clearAllMocks())

describe('the Dreams state', () => {
  it('counts what waits, and keeps the last count when the database is asleep', async () => {
    dreamWaiting.mockResolvedValueOnce({ count: 2, titles: ['Today', 'Work'] })
    await d.readWaiting()
    dreamWaiting.mockRejectedValueOnce('asleep')
    await d.readWaiting()
    expect([d.waiting.value, d.titles.value]).toEqual([2, ['Today', 'Work']])
  })

  it('sends each press to its own command, No never to Undo', async () => {
    dreamChanges.mockResolvedValue([{ id: 7, state: 'proposed', target: 'Today' }])
    await d.answer({ id: 7 }, 'dismiss')
    expect(dreamDismiss).toHaveBeenCalledWith(7)
    expect(dreamUndo).not.toHaveBeenCalled()
    await d.answer({ id: 7 }, 'accept')
    await d.answer({ id: 7 }, 'undo')
    expect(dreamAccept).toHaveBeenCalledWith(7)
    expect(dreamUndo).toHaveBeenCalledWith(7)
    expect([d.waiting.value, d.titles.value]).toEqual([1, ['Today']])
  })

  it('says why an answer was refused and reads the changes again', async () => {
    dreamAccept.mockRejectedValueOnce('"Today" changed since this was proposed.')
    await d.answer({ id: 7 }, 'accept')
    expect(d.problem.value).toBe('"Today" changed since this was proposed.')
    expect(dreamChanges).toHaveBeenCalledTimes(1)
    expect(d.pressing.value).toBe(0)
  })

  it('dreams at night beside a painting nobody saved, and waits for what runs', async () => {
    vi.useFakeTimers({ now: new Date(2027, 0, 2, 4, 0) })
    busyTimes.lastInput = 0
    d.night.value = true
    reportBusy('chat:main:1', true, 0)
    expect(await d.nightTick()).toBe(false)
    reportBusy('chat:main:1', false, 0)
    reportBusy('unsaved:paint', true, 0)
    reportBusy('window:studio:unsaved:paint', true, 0)
    expect(await d.nightTick()).toBe(true)
    expect(dreamNow).toHaveBeenCalledTimes(1)
    reportBusy('unsaved:paint', false, 0)
    reportBusy('window:studio:unsaved:paint', false, 0)
    d.night.value = false
    vi.useRealTimers()
  })

  it('runs one dream at a time, and an update waits for it', async () => {
    let end
    dreamNow.mockImplementationOnce(() => new Promise((done) => (end = done)))
    const first = d.dream()
    await d.dream()
    expect(busyNow().reasons).toContain('dream')
    end(['DREAM proposed #8 drop "Today" - waiting'])
    await first
    expect(dreamNow).toHaveBeenCalledTimes(1)
    expect(busyNow().reasons).not.toContain('dream')
    expect(d.said.value).toBe('1 new change waits for you.')
    expect(dreamAccept).not.toHaveBeenCalled()
  })

  it('turns the night switch only once it is saved', async () => {
    await d.setNight(true)
    expect(saveSettings).toHaveBeenCalledWith({ theme: 'a', dreamAtNight: true })
    expect(d.night.value).toBe(true)
    saveSettings.mockRejectedValueOnce('The settings could not be saved.')
    await d.setNight(false)
    expect(d.night.value).toBe(true)
    expect(d.problem.value).toBe('The settings could not be saved.')
  })
})
