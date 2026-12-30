import { beforeEach, describe, expect, it, vi } from 'vitest'

const core = vi.hoisted(() => ({ albums: [], songs: [], albumsFail: false, songsFail: false }))
vi.mock('../../api/castle.js', () => ({
  musicAlbums: vi.fn(async () => {
    if (core.albumsFail) throw 'The MUSIC room is turned off in Settings.'
    return core.albums
  }),
  studioLibrary: vi.fn(async () => {
    if (core.songsFail) throw 'The library could not be read.'
    return { songs: core.songs }
  }),
}))
vi.mock('@tauri-apps/api/core', () => ({ convertFileSrc: (path) => `asset://${path}` }))
vi.mock('@tauri-apps/api/event', () => ({ emit: vi.fn(async () => {}), listen: vi.fn(async () => () => {}) }))

// The audio element, as far as the player asks of it: the browser's own order of events, nothing heard.
class FakeAudio extends EventTarget {
  static last = null
  static refuse = null
  constructor() {
    super()
    Object.assign(this, { paused: true, ended: false, error: null, currentTime: 0, duration: NaN, volume: 1, loop: false, url: null, loads: 0 })
    FakeAudio.last = this
  }
  say(name) {
    this.dispatchEvent(new Event(name))
  }
  set src(url) {
    Object.assign(this, { url, paused: true, ended: false, currentTime: 0, duration: 200 })
  }
  getAttribute() {
    return this.url
  }
  load() {
    this.loads += 1
    Object.assign(this, { ended: false, error: null, currentTime: 0 })
  }
  async play() {
    if (FakeAudio.refuse) throw Object.assign(new Error('no'), { name: FakeAudio.refuse })
    if (!this.paused) return
    this.paused = false
    this.say('play')
  }
  pause() {
    if (this.paused) return
    this.paused = true
    this.say('pause')
  }
  // the end of the song: paused, `pause`, then `ended`
  finish() {
    Object.assign(this, { currentTime: 200, ended: true, paused: true })
    this.say('timeupdate')
    this.say('pause')
    this.say('ended')
  }
  at(seconds) {
    this.currentTime = seconds
    this.say('timeupdate')
  }
}

const rain = { slug: 'rain', title: 'Rain', lyrics: 'one\ntwo', approved: [], takes: [{ take: 1, path: 'rain.mp3' }] }
const lanterns = { slug: 'lanterns', title: 'Paper Lanterns', lyrics: '', approved: [], takes: [{ take: 1, path: 'lanterns.mp3' }] }
const ALBUMS = [{ folder: 'first', title: "Rin's First Songs", cover: 'cover.png', tracks: [rain, lanterns] }]

let kept
let said
const settle = async () => {
  for (let i = 0; i < 12; i++) await Promise.resolve()
}
async function fresh() {
  vi.resetModules()
  const music = await import('./musicPlayer.js')
  const { sound, setSilent, setVolume } = await import('../sound.js')
  return { ...music, sound, setSilent, setVolume, audio: () => FakeAudio.last }
}

beforeEach(() => {
  kept = new Map()
  said = []
  Object.assign(core, { albums: ALBUMS, songs: [], albumsFail: false, songsFail: false })
  FakeAudio.last = null
  FakeAudio.refuse = null
  const page = new EventTarget()
  page.addEventListener('castle-music', (e) => said.push(e.detail))
  vi.stubGlobal('window', page)
  vi.stubGlobal('Audio', FakeAudio)
  vi.stubGlobal('fetch', vi.fn(async () => ({ ok: false })))
  vi.stubGlobal('localStorage', { getItem: (k) => kept.get(k) ?? null, setItem: (k, v) => kept.set(k, v) })
})

describe('the one music player', () => {
  it('makes no sound and opens no file until a song is played', async () => {
    const m = await fresh()
    await m.loadLibrary()
    expect(m.player.library).toHaveLength(1)
    expect(m.audio()).toBeNull()
    expect([...m.bars(3)]).toEqual([0, 0, 0])
  })

  it('plays the first song when none was chosen, and pauses it', async () => {
    const m = await fresh()
    await m.toggle()
    expect(m.audio().url).toBe('asset://rain.mp3')
    expect(m.player).toMatchObject({ playing: true, title: 'Rain', subtitle: "Rin's First Songs", cover: 'cover.png' })
    await m.toggle()
    expect(m.player.playing).toBe(false)
  })

  it('asks WORLD to step aside once for the whole album, and to come back at its end', async () => {
    const m = await fresh()
    await m.toggle()
    expect(said).toEqual([{ song: true }])
    m.audio().finish()
    await settle()
    expect(m.player.title).toBe('Paper Lanterns')
    expect(m.player.playing).toBe(true)
    // nothing was said between the two songs
    expect(said).toEqual([{ song: true }])
    m.audio().finish()
    await settle()
    expect(m.player.playing).toBe(false)
    expect(said).toEqual([{ song: true }, { song: false }])
  })

  it('lets WORLD come back while a song is paused', async () => {
    const m = await fresh()
    await m.toggle()
    m.pause()
    expect(said).toEqual([{ song: true }, { song: false }])
  })

  it('repeats the album, or one song inside the player itself, and remembers which', async () => {
    const m = await fresh()
    await m.loadLibrary()
    m.cycleRepeat()
    await m.play('first', 1)
    m.audio().finish()
    await settle()
    expect(m.player.title).toBe('Rain')
    m.cycleRepeat()
    expect(m.audio().loop).toBe(true)
    expect((await fresh()).player.repeat).toBe('song')
  })

  it('goes to the next song and back, and its next button rests at the end', async () => {
    const m = await fresh()
    await m.toggle()
    expect(m.hasNext()).toBe(true)
    await m.next()
    expect(m.player.title).toBe('Paper Lanterns')
    expect(m.hasNext()).toBe(false)
    m.audio().at(20)
    m.prev()
    expect(m.player.time).toBe(0)
    await m.prev()
    expect(m.player.title).toBe('Rain')
  })

  it('goes to a second of the song and never past its end', async () => {
    const m = await fresh()
    await m.toggle()
    m.audio().at(1)
    m.seek(90)
    expect(m.audio().currentTime).toBe(90)
    m.seek(900)
    expect(m.player.time).toBe(200)
    m.seek(NaN)
    expect(m.player.time).toBe(200)
  })

  it('shows the song of last time standing still, and begins where it was', async () => {
    const first = await fresh()
    await first.toggle()
    first.audio().at(41)
    first.pause()
    FakeAudio.last = null
    const again = await fresh()
    await again.loadLibrary()
    expect(again.player).toMatchObject({ title: 'Rain', time: 41, duration: 200, playing: false })
    expect(again.audio()).toBeNull()
    again.seek(50)
    await again.toggle()
    expect(again.audio().currentTime).toBe(50)
  })

  it('begins afresh when the song of last time is gone', async () => {
    kept.set('castle-music:song', '{"folder":"gone","slug":"rain","time":4,"duration":9}')
    const m = await fresh()
    await m.loadLibrary()
    expect(m.player.take).toBeNull()
  })

  it("follows the top bar's volume and its silence", async () => {
    const m = await fresh()
    m.setVolume(0.2)
    await m.toggle()
    expect(m.audio().volume).toBeCloseTo(0.4)
    m.setVolume(0.4)
    expect(m.audio().volume).toBeCloseTo(0.8)
    m.setSilent(true)
    expect(m.audio().volume).toBe(0)
    m.setSilent(false)
    expect(m.audio().volume).toBeCloseTo(0.8)
  })

  it('says plainly when a song cannot be played, and WORLD comes back', async () => {
    const m = await fresh()
    await m.toggle()
    m.audio().say('error')
    expect(m.player).toMatchObject({ playing: false, error: 'This song could not be played.' })
    expect(said.at(-1)).toEqual({ song: false })
  })

  it('says nothing about a song that was left for another one', async () => {
    const m = await fresh()
    await m.loadLibrary()
    FakeAudio.refuse = 'AbortError'
    expect(await m.play('first', 0)).toBe(false)
    expect(m.player.error).toBe('')
    FakeAudio.refuse = 'NotSupportedError'
    expect(await m.play('first', 1)).toBe(false)
    expect(m.player.error).toBe('This song could not be played.')
  })

  it("reads STUDIO's songs while MUSIC STUDIO is removed, and says so only when nothing can be read", async () => {
    Object.assign(core, { albumsFail: true, songs: [{ path: 'D:\\m\\music\\lone-star.mp3', name: 'lone-star.mp3', group: null }] })
    const m = await fresh()
    await m.loadLibrary()
    expect(m.player.library[0].tracks[0].title).toBe('Lone Star')
    expect(m.player.error).toBe('')
    core.songsFail = true
    const none = await fresh()
    await none.loadLibrary()
    expect(none.player).toMatchObject({ read: false, error: 'Your songs could not be read.' })
    core.songsFail = false
    await none.loadLibrary()
    expect(none.player).toMatchObject({ read: true, error: '' })
  })

  it('keeps its place when a new song joins the album', async () => {
    const m = await fresh()
    await m.toggle()
    const dawn = { ...lanterns, slug: 'dawn', title: 'Dawn', takes: [{ take: 1, path: 'dawn.mp3' }] }
    core.albums = [{ ...ALBUMS[0], tracks: [dawn, rain, lanterns] }]
    await m.loadLibrary(true)
    expect(m.player.trackIndex).toBe(1)
    await m.next()
    expect(m.player.title).toBe('Paper Lanterns')
  })

  it('lights the sung line from the timing beside the take', async () => {
    fetch.mockImplementation(async (url) => ({ ok: url === 'asset://rain.timing.json', text: async () => '{"lines":[2,10]}' }))
    const m = await fresh()
    await m.toggle()
    await settle()
    m.audio().at(5)
    expect(m.player.lyric).toBe('one')
    m.audio().at(11)
    expect(m.player.lyric).toBe('two')
  })
})
