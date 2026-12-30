import { describe, expect, it, vi, beforeEach } from 'vitest'
vi.mock('./castle.js', () => ({ terminalState: vi.fn(), sendMessage: vi.fn() }))
import { sendMessage, terminalState } from './castle.js'
import { askCompanion } from './ask.js'

describe('asking the companion from a room', () => {
  beforeEach(() => vi.clearAllMocks())

  it('sends every line as one request, without empty ones', async () => {
    terminalState.mockResolvedValue({ running: true })
    await askCompanion(['Paint a wallpaper.', '', 'Tell me when you are done.'], 'Alice')
    expect(sendMessage).toHaveBeenCalledWith('Paint a wallpaper.\nTell me when you are done.')
  })

  it('passes on why nothing was sent', async () => {
    terminalState.mockResolvedValue({ running: true })
    sendMessage.mockRejectedValueOnce('Answer that first.')
    await expect(askCompanion(['Paint a wallpaper.'], 'Alice')).rejects.toBe('Answer that first.')
  })

  it('asks for the companion to be woken first', async () => {
    terminalState.mockResolvedValue({ running: false })
    await expect(askCompanion(['Paint a wallpaper.'], 'Alice')).rejects.toThrow('Wake Alice first')
    expect(sendMessage).not.toHaveBeenCalled()
  })
})
