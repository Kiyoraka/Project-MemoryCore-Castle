import { describe, expect, it, vi, beforeEach } from 'vitest'
vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(), Channel: class {} }))
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }))
vi.mock('../components/typeline.js', () => ({ typeLine: vi.fn() }))
import { invoke } from '@tauri-apps/api/core'
import { chatHistory } from './castle.js'
import { devRoom } from '../views/dev/devtabs.js'

describe("a Chat's history when it is drawn", () => {
  beforeEach(() => vi.clearAllMocks())

  it("rewinds a DEV tab's record, so a Chat drawn again (a room moved window) reads it from the start", async () => {
    invoke.mockResolvedValue(undefined)
    await expect(chatHistory(devRoom(2))).resolves.toEqual([])
    expect(invoke).toHaveBeenCalledWith('dev_chat_rewind', { slot: 2 })
    expect(invoke).not.toHaveBeenCalledWith('chat_history', expect.anything())
  })

  it('asks the core for the history of every other room, as before', async () => {
    invoke.mockResolvedValue([{ id: 'a' }])
    await expect(chatHistory('main')).resolves.toEqual([{ id: 'a' }])
    expect(invoke).toHaveBeenCalledWith('chat_history', { room: 'main' })
    expect(invoke).not.toHaveBeenCalledWith('dev_chat_rewind', expect.anything())
  })
})
