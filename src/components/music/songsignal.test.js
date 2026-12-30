import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createRenderer, ssrContextKey } from 'vue'

const bus = vi.hoisted(() => ({ heard: new Map(), told: [] }))
vi.mock('@tauri-apps/api/event', () => ({
  emit: vi.fn(async (name, payload) => void bus.told.push([name, payload])),
  listen: vi.fn(async (name, fn) => {
    bus.heard.set(name, fn)
    return () => bus.heard.delete(name)
  }),
}))
vi.mock('@tauri-apps/api/core', () => ({ convertFileSrc: (path) => path }))
vi.mock('../../api/castle.js', () => ({
  getSettings: vi.fn(async () => ({ settings: { world: { music: true, volume: 0.3 } } })),
  storyBeat: vi.fn(async () => null),
  studioLibrary: vi.fn(async () => ({ songs: [] })),
  worldScreens: vi.fn(async () => []),
}))

class FakeAudio {
  static all = []
  constructor() {
    this.paused = true
    this.dataset = {}
    FakeAudio.all.push(this)
  }
  async play() {
    this.paused = false
  }
  pause() {
    this.paused = true
  }
}

// Only the setup of a component and its life matter here, so nothing is drawn.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })
function mount(component, props = {}) {
  const app = createApp({ ...component, render: () => null }, props)
  // the tests compile a component for a server, which asks for this
  app.provide(ssrContextKey, {})
  const state = app.mount({}).$.setupState
  return { state, unmount: () => app.unmount() }
}
const settle = () => new Promise((done) => setTimeout(done, 5))
const say = (detail) => window.dispatchEvent(new CustomEvent('castle-music', { detail }))

let signal
beforeEach(async () => {
  bus.heard.clear()
  bus.told.length = 0
  FakeAudio.all.length = 0
  vi.stubGlobal('window', Object.assign(new EventTarget(), { matchMedia: () => null }))
  vi.stubGlobal('document', Object.assign(new EventTarget(), { visibilityState: 'visible' }))
  vi.stubGlobal('Audio', FakeAudio)
  vi.resetModules()
  signal = await import('./songsignal.js')
})

describe('the word that a song plays', () => {
  it('is said once at each change, in this window and to the others', () => {
    const heard = []
    const stop = signal.hearSong((on) => heard.push(on))
    signal.saySong(true)
    signal.saySong(true)
    signal.saySong(false)
    expect(heard).toEqual([true, false])
    expect(bus.told.filter(([name]) => name === 'castle-song').map(([, on]) => on)).toEqual([true, false])
    stop()
    signal.saySong(true)
    expect(heard).toEqual([true, false])
  })

  it('is heard from another window, and asked for by one that opens in the middle of a song', async () => {
    const heard = []
    signal.hearSong((on) => heard.push(on))
    await settle()
    expect(bus.told).toEqual([['castle-song-ask', undefined]])
    bus.heard.get('castle-song')({ payload: true })
    expect(signal.songPlays()).toBe(true)
    expect(heard).toEqual([true])
  })

  it("is answered by the player's window, which never listens to its own late words", async () => {
    const heard = []
    signal.hearSong((on) => heard.push(on))
    signal.saySong(true)
    signal.saySong(false)
    bus.heard.get('castle-song')({ payload: true })
    expect(signal.songPlays()).toBe(false)
    bus.told.length = 0
    bus.heard.get('castle-song-ask')({})
    expect(bus.told).toEqual([['castle-song', false]])
    expect(heard).toEqual([true, false])
  })

  it('passes by the volume, the switch and the screens', () => {
    const heard = []
    signal.hearSong((on) => heard.push(on))
    say({ volume: 0.2 })
    say({ screens: true })
    say({ stage: true })
    expect(heard).toEqual([])
  })
})

describe('the places that hear castle-music', () => {
  it("Castle's own music steps aside for a song and comes back, and still follows its switch and volume", async () => {
    const { default: AmbientMusic } = await import('../AmbientMusic.vue')
    const { state, unmount } = mount(AmbientMusic)
    await settle()
    expect(state.enabled).toBe(true)
    signal.saySong(true)
    expect(state.enabled).toBe(false)
    say({ volume: 0.7 })
    expect(state.volume).toBe(0.7)
    signal.saySong(false)
    expect(state.enabled).toBe(true)
    say({ stage: true })
    expect(state.enabled).toBe(false)
    say({ stage: false, music: false })
    expect(state.enabled).toBe(false)
    unmount()
  })

  it('a wallpaper sound goes on softly under a song and keeps its volume', async () => {
    const { default: ThemeSound } = await import('../ThemeSound.vue')
    const { state, unmount } = mount(ThemeSound, { theme: { motionSoundUrl: 'waves.mp3' }, enabled: false })
    await settle()
    signal.saySong(true)
    expect(state.volume).toBe(0.3)
    say({ volume: 0.9 })
    expect(state.volume).toBe(0.9)
    unmount()
  })

  it("STORY's own tune waits for the song, and gives Castle's music its place back meanwhile", async () => {
    const { useStage } = await import('../stage/useStage.js')
    const said = []
    window.addEventListener('castle-music', (e) => 'stage' in e.detail && said.push(e.detail.stage))
    const world = () => ({ id: 'w', music: ['tune.mp3'], scenes: [] })
    const { unmount } = mount({ setup: () => useStage({ world, companion: () => 'Lyra', portrait: () => '', active: () => true, say: () => {} }) })
    const tune = FakeAudio.all.find((a) => a.dataset.src === 'tune.mp3')
    expect(tune.paused).toBe(false)
    signal.saySong(true)
    expect(tune.paused).toBe(true)
    signal.saySong(false)
    expect(tune.paused).toBe(false)
    expect(said).toEqual([true, false, true])
    unmount()
    expect(tune.paused).toBe(true)
  })

  it('a world on another screen waits for the song too', async () => {
    const { default: WorldWindow } = await import('../../worlds/WorldWindow.vue')
    const { state, unmount } = mount(WorldWindow, { initial: { lead: true, music: true, config: {} } })
    await settle()
    expect(state.songOn).toBe(false)
    bus.heard.get('castle-song')({ payload: true })
    expect(state.songOn).toBe(true)
    unmount()
  })
})
