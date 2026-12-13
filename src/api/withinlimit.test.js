import { describe, expect, it, vi } from 'vitest'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(), convertFileSrc: (p) => p, Channel: class {} }))
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => {}) }))

const { withinLimit } = await import('./castle.js')

describe('withinLimit', () => {
  it('gives the answer when it comes in time', async () => {
    await expect(withinLimit(Promise.resolve('done'), 50, 'too long')).resolves.toBe('done')
  })

  it('stops waiting with its words when the answer never comes', async () => {
    await expect(withinLimit(new Promise(() => {}), 20, 'The check took too long.')).rejects.toThrow('The check took too long.')
  })
})
