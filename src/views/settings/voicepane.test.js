import { readFileSync } from 'node:fs'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createRenderer, nextTick, ref, ssrContextKey } from 'vue'

const api = vi.hoisted(() => ({ voicesList: vi.fn(), voiceSample: vi.fn() }))
vi.mock('../../api/castle.js', () => api)
const { default: VoicePane } = await import('./VoicePane.vue')
const { SETTINGS_PAGE } = await import('./settingsPage.js')

// The pane's own state with nothing drawn: there is no DOM library here.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })
const RIN = { id: 'aaa111', name: 'Rin', about: '', sample: true }
const kept = (masked) => [{ name: 'elevenlabs', set: !!masked, masked }]
const settle = async () => { for (let i = 0; i < 5; i++) await nextTick() }
const later = () => { let answer; const promise = new Promise((resolve) => (answer = resolve)); return { promise, answer } }

function opened(masked = 'sk_1', voiceId = 'aaa111') {
  const page = { settings: ref({ voiceId }), keys: ref(kept(masked)), locked: ref(false), saveRow: vi.fn(), rows: { failed: vi.fn(), clear: vi.fn() } }
  const app = createApp({ ...VoicePane, render: () => null })
  const pane = app.provide(ssrContextKey, {}).provide(SETTINGS_PAGE, page).mount({}).$.setupState
  return { app, page, pane }
}

let sounds
beforeEach(() => {
  vi.clearAllMocks()
  sounds = []
  api.voicesList.mockResolvedValue([RIN])
  api.voiceSample.mockResolvedValue('data:audio/mpeg;base64,AA==')
  vi.stubGlobal('Audio', class { constructor(from) { this.from = from; this.play = vi.fn(async () => {}); this.pause = vi.fn(); sounds.push(this) } })
})

describe('the preferred voice', () => {
  it('saves the chosen voice, and the default as no choice', () => {
    const { page, pane } = opened()
    pane.choose('bbb222')
    expect(page.saveRow).toHaveBeenLastCalledWith('preferred-voice', { voiceId: 'bbb222' })
    pane.choose('')
    expect(page.saveRow).toHaveBeenLastCalledWith('preferred-voice', { voiceId: null })
  })

  it('saves a written ID trimmed, and refuses what cannot be one', () => {
    const { page, pane } = opened()
    pane.write(' ccc333 ')
    expect(page.saveRow).toHaveBeenLastCalledWith('preferred-voice-id', { voiceId: 'ccc333' })
    page.saveRow.mockClear()
    pane.write('https://elevenlabs.io')
    expect(page.saveRow).not.toHaveBeenCalled()
    expect(page.rows.failed).toHaveBeenCalledWith('preferred-voice-id', expect.any(String))
  })

  it('asks for no list without a key, and says why the list was refused', async () => {
    const none = opened('')
    await settle()
    expect(api.voicesList).not.toHaveBeenCalled()
    expect(none.pane.line).toContain('Needs an ElevenLabs key')
    api.voicesList.mockRejectedValue('Give it Voices: Read')
    const { pane } = opened()
    await settle()
    expect(pane.refused).toBe('Give it Voices: Read')
    expect(pane.reading).toBe(false)
  })

  it("never shows an older key's voices over a newer key's", async () => {
    const old = later()
    api.voicesList.mockReturnValueOnce(old.promise).mockResolvedValueOnce([{ ...RIN, name: 'New' }])
    const { page, pane } = opened()
    page.keys.value = kept('sk_2')
    await settle()
    old.answer([{ ...RIN, name: 'Old' }])
    await settle()
    expect(pane.voices.map((v) => v.name)).toEqual(['New'])
  })
})

describe('hearing a voice', () => {
  it('stops when the key goes or the page closes', async () => {
    const { app, page, pane } = opened()
    await pane.play()
    expect(pane.playing).toBe(true)
    page.keys.value = kept('')
    await settle()
    expect(sounds[0].pause).toHaveBeenCalled()
    expect(pane.playing).toBe(false)
    await pane.play()
    app.unmount()
    expect(sounds[1].pause).toHaveBeenCalled()
  })

  it('plays nothing when the page closed while the sample was on its way', async () => {
    const slow = later()
    api.voiceSample.mockReturnValue(slow.promise)
    const { app, pane } = opened()
    const playing = pane.play()
    app.unmount()
    slow.answer('data:audio/mpeg;base64,AA==')
    await playing
    expect(sounds).toEqual([])
  })

  it('says under the row why a sample was not played', async () => {
    api.voiceSample.mockRejectedValue('The sample could not be fetched.')
    const { page, pane } = opened()
    await pane.play()
    expect(page.rows.failed).toHaveBeenCalledWith('preferred-voice', 'The sample could not be fetched.', 'Not played')
    expect(pane.playing).toBe(false)
  })
})

describe('where the preferred voice reaches', () => {
  const read = (path) => readFileSync(new URL(`../../../${path}`, import.meta.url), 'utf8')
  it("goes to the companion's session and to a DEV tab, and speaks a brain's reply", () => {
    for (const file of ['session.rs', 'dev.rs']) expect(read(`src-tauri/src/${file}`), file).toContain('env::voice_env(settings.voice_id.as_deref())')
    expect(read('src-tauri/src/roomvoice.rs')).toContain('eleven_speak(&key, home_voice_for(settings)')
  })
  it('is on the Keys page', () => {
    expect(read('src/views/SettingsView.vue')).toContain('<VoicePane />')
  })
})
