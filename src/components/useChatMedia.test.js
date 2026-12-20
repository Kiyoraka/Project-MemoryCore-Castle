import { beforeEach, describe, expect, it, vi } from 'vitest'

// The core and the asset protocol, as the page sees them: a file link for an allowed file.
vi.mock('../api/castle.js', () => ({
  chatMedia: vi.fn(async () => 'data:image/png;base64,AAAA'),
  chatMediaStream: vi.fn(async () => undefined),
}))
vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path) => `http://asset.localhost/${encodeURIComponent(path)}`,
}))

// Node has no Audio: a small stand-in that remembers what it was given.
class FakeAudio {
  constructor(src) {
    this.src = src
    this.paused = true
    this.ended = false
  }
  addEventListener() {}
  pause() {}
  play() {
    return Promise.resolve()
  }
}
globalThis.Audio = FakeAudio

const { chatMedia, chatMediaStream } = await import('../api/castle.js')
const { useChatMedia } = await import('./useChatMedia.js')

describe('useChatMedia', () => {
  beforeEach(() => {
    chatMedia.mockClear()
    chatMediaStream.mockClear()
  })

  it('shows a picture and a voice from their files, never as a data URL', async () => {
    const { media, loadMedia } = useChatMedia(() => 'main')
    const picture = await loadMedia({ path: 'C:\\shots\\a.png', role: 'picture' })
    const voice = await loadMedia({ path: 'C:\\voice\\b.m4a', role: 'voice' })
    expect(picture).toBe('http://asset.localhost/C%3A%5Cshots%5Ca.png')
    expect(voice).toBe('http://asset.localhost/C%3A%5Cvoice%5Cb.m4a')
    expect(media['C:\\shots\\a.png']).toBe(picture)
    expect(chatMediaStream).toHaveBeenCalledWith('C:\\shots\\a.png', 'main')
    expect(chatMediaStream).toHaveBeenCalledWith('C:\\voice\\b.m4a', 'main')
    expect(chatMedia).not.toHaveBeenCalled()
  })

  it('asks the core once for a file it already shows', async () => {
    const { loadPath } = useChatMedia(() => 'dev:1')
    await loadPath('D:\\drop.webp')
    await loadPath('D:\\drop.webp')
    expect(chatMediaStream).toHaveBeenCalledTimes(1)
    expect(chatMediaStream).toHaveBeenCalledWith('D:\\drop.webp', 'dev:1')
  })

  it('a file the core refuses shows by name (null), and no data URL is asked instead', async () => {
    chatMediaStream.mockRejectedValueOnce(new Error('That file is not one Chat has shown this session.'))
    const { media, loadMedia } = useChatMedia(() => 'main')
    expect(await loadMedia({ path: 'C:\\Windows\\win.ini', role: 'picture' })).toBeNull()
    expect(media['C:\\Windows\\win.ini']).toBeNull()
    expect(chatMedia).not.toHaveBeenCalled()
  })

  it('gives the pixels only when asked, for the markup sheet', async () => {
    const { media, pixelsOf } = useChatMedia(() => 'story')
    expect(await pixelsOf('C:\\shots\\a.png')).toBe('data:image/png;base64,AAAA')
    expect(chatMedia).toHaveBeenCalledWith('C:\\shots\\a.png', 'story')
    expect(media['C:\\shots\\a.png']).toBeUndefined()
  })
})
