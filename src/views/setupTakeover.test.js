import { beforeEach, describe, expect, it, vi } from 'vitest'

vi.mock('../api/castle.js', () => ({
  takeoverFound: vi.fn(),
  takeoverBring: vi.fn(),
  getSettings: vi.fn(),
  saveSettings: vi.fn(async (settings) => ({ settings })),
}))

import { getSettings, saveSettings, takeoverBring, takeoverFound } from '../api/castle.js'
import { bringAcross, findOldCastle, foundLine, reportLine } from './setupTakeover.js'

const old = { found: true, memoryFolder: 'D:\\MemoryCore', theme: 'crystal', hasDatabase: true, keyCount: 3, stillInstalled: false, machineWide: false }

beforeEach(() => vi.clearAllMocks())

describe('bringing the public Castle across', () => {
  it('offers the old Castle only when one is found', async () => {
    takeoverFound.mockResolvedValueOnce(old)
    expect(await findOldCastle()).toEqual(old)
    takeoverFound.mockResolvedValueOnce({ found: false })
    expect(await findOldCastle()).toBeNull()
    takeoverFound.mockRejectedValueOnce(new Error('outside Castle'))
    expect(await findOldCastle()).toBeNull()
  })

  it('says in one line what it found', () => {
    expect(foundLine(old, (id) => ({ crystal: 'Crystal' })[id])).toBe('D:\\MemoryCore · 3 keys · database · Crystal')
    expect(foundLine({ ...old, keyCount: 1, hasDatabase: false, theme: 'gone' }, () => undefined)).toBe('D:\\MemoryCore · 1 key · gone')
    expect(foundLine({ found: true, keyCount: 0 })).toBe('')
  })

  it('says what came across', () => {
    expect(reportLine({ copiedFiles: 12, keys: 3, movedFolders: ['mariadb', 'node'], notes: [] })).toBe('Brought across: 12 files · 3 keys · mariadb, node.')
    expect(reportLine({ copiedFiles: 1, keys: 1, movedFolders: [] })).toBe('Brought across: 1 file · 1 key.')
    expect(reportLine({ copiedFiles: 0, keys: 0, movedFolders: [] })).toBe('Nothing new needed bringing across.')
  })

  it('brings it across and saves the settings with setup done, as Finish does', async () => {
    const report = { copiedFiles: 4, keys: 3, movedFolders: ['mariadb'], notes: ['The old Castle\'s Sentinel is still set up.'] }
    takeoverBring.mockResolvedValueOnce(report)
    getSettings.mockResolvedValueOnce({ settings: { memoryFolder: 'D:\\MemoryCore', companionName: 'Lyra', setupDone: true, startWithWindows: true } })
    const done = await bringAcross()
    expect(done.report).toEqual(report)
    expect(saveSettings).toHaveBeenCalledWith({ memoryFolder: 'D:\\MemoryCore', companionName: 'Lyra', setupDone: true, startWithWindows: true })
    expect(done.settings.companionName).toBe('Lyra')
  })

  it('saves nothing when the old Castle named no memory folder', async () => {
    takeoverBring.mockResolvedValueOnce({ copiedFiles: 1, keys: 0, movedFolders: [], notes: [] })
    getSettings.mockResolvedValueOnce({ settings: { memoryFolder: null, setupDone: false } })
    const done = await bringAcross()
    expect(done.settings).toBeNull()
    expect(saveSettings).not.toHaveBeenCalled()
  })

  it('keeps setup open when the old database stayed behind, so it is offered again', async () => {
    takeoverBring.mockResolvedValueOnce({ copiedFiles: 3, keys: 2, movedFolders: ['models'], notes: ['still answers'], databaseLeft: true })
    const done = await bringAcross()
    expect(done.settings).toBeNull()
    expect(done.report.databaseLeft).toBe(true)
    expect(saveSettings).not.toHaveBeenCalled()
  })

  it('lets a failed bring reach the page', async () => {
    takeoverBring.mockRejectedValueOnce('Windows did not name the AppData folders.')
    await expect(bringAcross()).rejects.toBe('Windows did not name the AppData folders.')
    expect(saveSettings).not.toHaveBeenCalled()
  })
})
