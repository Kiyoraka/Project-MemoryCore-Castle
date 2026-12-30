import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { quietPlayers } from './soundquiet.js'
import { isSoundKey } from './soundkeys.js'

const api = vi.hoisted(() => ({ getSettings: vi.fn(), soundSet: vi.fn(), onSound: vi.fn() }))
vi.mock('../api/castle.js', () => api)

// sound.js reads the saved choice as it loads, so each test loads its own
let hear
async function load(settings = { soundSilent: false, world: { volume: 0.5 } }) {
  vi.resetModules()
  api.getSettings.mockResolvedValue({ settings })
  api.soundSet.mockResolvedValue(undefined)
  api.onSound.mockImplementation(async (handler) => (hear = handler))
  const module = await import('./sound.js')
  await vi.advanceTimersByTimeAsync(0)
  return module
}

beforeEach(() => vi.useFakeTimers())
afterEach(() => {
  vi.useRealTimers()
  vi.clearAllMocks()
})

describe("Castle's sound", () => {
  it('gives the names the other rooms build on, and no more', async () => {
    expect(Object.keys(await load()).sort()).toEqual(['follow', 'loudness', 'setSilent', 'setVolume', 'sound', 'voiceLevel', 'watchSound'])
  })

  it('keeps a voice as loud as it always was in the middle, and lowers it with the slider', async () => {
    const { follow, setVolume, voiceLevel } = await load()
    expect([voiceLevel(), voiceLevel(0.6)]).toEqual([1, 0.6])
    const player = {}
    const stop = follow(player)
    setVolume(0.25)
    expect(player.volume).toBe(0.5)
    setVolume(1)
    expect(player.volume).toBe(1)
    stop()
    setVolume(0)
    expect([player.volume, voiceLevel()]).toEqual([1, 0])
  })

  it('starts as it was left: the kept silence, and the volume an older Castle kept for the music', async () => {
    const { sound, loudness } = await load({ soundSilent: true, world: { volume: 0.3 } })
    expect({ ...sound }).toEqual({ silent: true, volume: 0.3 })
    expect(loudness()).toBe(0)
    const old = await load({ world: { volume: 0.8 } })
    expect({ ...old.sound }).toEqual({ silent: false, volume: 0.8 })
  })

  it('plays a sound at its own level times the volume, never past full, and not at all while silent', async () => {
    const { loudness, setSilent } = await load()
    expect(loudness()).toBe(0.5)
    expect(loudness(0.4)).toBeCloseTo(0.2)
    expect(loudness(9)).toBe(0.5)
    expect(loudness(NaN)).toBe(0)
    setSilent(true)
    expect(loudness(1)).toBe(0)
    setSilent(false)
    expect(loudness(1)).toBe(0.5)
  })

  it('tells a watcher now and at each change, until it is stopped', async () => {
    const { setSilent, setVolume, watchSound } = await load()
    const heard = []
    const stop = watchSound((now) => heard.push([now.silent, now.volume]))
    setSilent(true)
    setVolume(0.7)
    setVolume(0.7)
    stop()
    setSilent(false)
    expect(heard).toEqual([[false, 0.5], [true, 0.5], [true, 0.7]])
  })

  it('saves the silence at once and a slide once, when it rests', async () => {
    const { setSilent, setVolume } = await load()
    setSilent(true)
    setVolume(0.6)
    setVolume(0.65)
    const last = setVolume(4)
    await vi.advanceTimersByTimeAsync(1000)
    expect(api.soundSet.mock.calls.map(([patch]) => patch)).toEqual([{ silent: true }, { volume: 1 }])
    expect(await last).toBe('')
  })

  it("follows another window's change, and is not put back by news older than its own", async () => {
    const { sound, setSilent } = await load()
    hear({ silent: true, volume: 0.2 })
    expect({ ...sound }).toEqual({ silent: true, volume: 0.2 })
    const done = setSilent(false)
    hear({ silent: true, volume: 0.2 })
    expect(sound.silent).toBe(false)
    await done
    hear({ silent: true, volume: 0.2 })
    expect(sound.silent).toBe(true)
  })

  it('stays silent when the choice cannot be saved, and says why', async () => {
    const { sound, setSilent } = await load()
    api.soundSet.mockRejectedValueOnce('The sound changed, but Castle could not save it for the next start.')
    expect(await setSilent(true)).toBe('The sound changed, but Castle could not save it for the next start.')
    expect(sound.silent).toBe(true)
  })
})

describe("the speaker's keys", () => {
  const press = (more) => ({ code: 'KeyK', key: 'K', ctrlKey: true, shiftKey: true, altKey: false, metaKey: false, ...more })
  it('are Ctrl+Shift+K, and Command instead of Ctrl on a Mac', () => {
    expect(isSoundKey(press(), false)).toBe(true)
    expect(isSoundKey(press({ code: 'KeyT' }), false)).toBe(true) // a layout with K elsewhere
    expect(isSoundKey(press(), true)).toBe(false)
    expect(isSoundKey(press({ ctrlKey: false, metaKey: true }), true)).toBe(true)
  })
  it('leave APPS (Ctrl+K), typing, a held key and a room that took them first alone', () => {
    expect(isSoundKey(press({ shiftKey: false }), false)).toBe(false)
    expect(isSoundKey(press({ ctrlKey: false }), false)).toBe(false)
    expect(isSoundKey(press({ altKey: true }), false)).toBe(false)
    expect(isSoundKey(press({ repeat: true }), false)).toBe(false)
    expect(isSoundKey(press({ defaultPrevented: true }), false)).toBe(false)
    expect(isSoundKey(press({ target: { closest: () => ({}) } }), false)).toBe(false)
  })
})

describe("a Mac's players, quieted by the page", () => {
  // the little of a page the module touches
  function page() {
    class Media extends EventTarget {
      real = false
      play() {
        this.playing = true
      }
    }
    Object.defineProperty(Media.prototype, 'muted', {
      configurable: true,
      get() {
        return this.real
      },
      set(on) {
        this.real = !!on
      },
    })
    class Context {
      speakers = {}
      createGain() {
        return { gain: { value: 1 }, connect: vi.fn() }
      }
    }
    Object.defineProperty(Context.prototype, 'destination', {
      configurable: true,
      get() {
        return this.speakers
      },
    })
    return { HTMLMediaElement: Media, AudioContext: Context, document: new EventTarget() }
  }

  it('silences what plays and what starts later, and gives each back as it was left', () => {
    const win = page()
    const quiet = quietPlayers(win)
    const song = new win.HTMLMediaElement()
    const muted = new win.HTMLMediaElement()
    song.play()
    muted.muted = true
    quiet(true)
    expect([song.real, song.muted, song.playing]).toEqual([true, false, true])
    const later = new win.HTMLMediaElement()
    later.play()
    expect(later.real).toBe(true)
    // a room mutes one meanwhile: remembered, and nothing is heard before Castle's sound is back
    later.muted = true
    song.muted = false
    expect(song.real).toBe(true)
    quiet(false)
    expect([song.real, muted.real, later.real]).toEqual([false, true, true])
  })

  it("holds the silence against a video's own speaker button", () => {
    const win = page()
    const quiet = quietPlayers(win)
    const video = new win.HTMLMediaElement()
    video.play()
    quiet(true)
    video.real = false
    video.dispatchEvent(new Event('volumechange'))
    expect(video.real).toBe(true)
  })

  it('stands between Web Audio and the speakers', () => {
    const win = page()
    const quiet = quietPlayers(win)
    const context = new win.AudioContext()
    const gate = context.destination
    expect(context.destination).toBe(gate)
    expect(gate.connect).toHaveBeenCalledWith(context.speakers)
    quiet(true)
    expect(gate.gain.value).toBe(0)
    expect(new win.AudioContext().destination.gain.value).toBe(0)
    quiet(false)
    expect(gate.gain.value).toBe(1)
  })

  it('does nothing where a page has no players', () => {
    expect(() => quietPlayers({})(true)).not.toThrow()
  })
})
