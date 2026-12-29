import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createRenderer, nextTick, ref, ssrContextKey } from 'vue'
import { DEFAULT_VIDEO, videoName, videoOptions } from './videochoice.js'

const api = vi.hoisted(() => ({ videoModels: vi.fn() }))
vi.mock('../../api/castle.js', () => api)
const { default: VideoPane } = await import('./VideoPane.vue')
const { SETTINGS_PAGE } = await import('./settingsPage.js')

const NEW = 'dreamina-seedance-2-6-261215'
const FLASH = 'dreamina-seedance-2-6-flash-261215'

describe('the names in the list', () => {
  it('reads a version from its id, and leaves another shape alone', () => {
    expect(videoName(NEW)).toBe('Seedance 2.6')
    expect(videoName(FLASH)).toBe('Seedance 2.6 Flash')
    expect(videoName('seedance-1-0-pro-fast-251015')).toBe('Seedance 1.0 Pro Fast')
    expect(videoName('seedance-next')).toBe('seedance-next')
  })

  it('puts the default first, says what retires, and dates two builds of one version', () => {
    expect(videoOptions([{ id: NEW }, { id: FLASH, retiring: true }], '')).toEqual([DEFAULT_VIDEO, { value: NEW, label: 'Seedance 2.6' }, { value: FLASH, label: 'Seedance 2.6 Flash, retiring' }])
    expect(videoOptions([{ id: NEW }, { id: 'dreamina-seedance-2-6-270101' }], '').map((o) => o.label)).toEqual([DEFAULT_VIDEO.label, 'Seedance 2.6 (261215)', 'Seedance 2.6 (270101)'])
  })

  it('keeps the chosen version in the list when the key no longer shows it', () => {
    expect(videoOptions([], NEW)).toEqual([DEFAULT_VIDEO, { value: NEW, label: 'Seedance 2.6' }])
    expect(videoOptions([{ id: NEW }], NEW)).toHaveLength(2)
  })
})

// The pane's own state with nothing drawn: there is no DOM library here.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })
const kept = (masked) => [{ name: 'seedance', set: !!masked, masked }]
const settle = async () => { for (let i = 0; i < 5; i++) await nextTick() }
function opened(masked = 'ark_1', videoModel = null) {
  const page = { settings: ref({ videoModel }), keys: ref(kept(masked)), locked: ref(false), saveRow: vi.fn() }
  const app = createApp({ ...VideoPane, render: () => null })
  const pane = app.provide(ssrContextKey, {}).provide(SETTINGS_PAGE, page).mount({}).$.setupState
  return { app, page, pane }
}

describe('the Seedance version in Settings', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    api.videoModels.mockResolvedValue([{ id: NEW, retiring: false }])
  })

  it('lists what the key can see and saves the choice, the default as none', async () => {
    const { page, pane } = opened()
    await settle()
    expect(pane.options.map((o) => o.value)).toEqual(['', NEW])
    pane.choose(NEW)
    expect(page.saveRow).toHaveBeenLastCalledWith('video-model', { videoModel: NEW })
    pane.choose('')
    expect(page.saveRow).toHaveBeenLastCalledWith('video-model', { videoModel: null })
  })

  it('asks for nothing without a key', async () => {
    const { pane } = opened('')
    await settle()
    expect(api.videoModels).not.toHaveBeenCalled()
    expect(pane.line).toContain('Needs a Seedance key')
  })

  it('says why a list was refused, and what an empty one means', async () => {
    api.videoModels.mockRejectedValueOnce('BytePlus refused this Seedance key.')
    const refused = opened()
    await settle()
    expect(refused.pane.refused).toContain('refused')
    expect(refused.pane.reading).toBe(false)
    api.videoModels.mockResolvedValueOnce([])
    const empty = opened()
    await settle()
    expect(empty.pane.refused).toContain('Activate one')
  })

  it("never shows an older key's list over a newer key's", async () => {
    let answer
    api.videoModels.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)))
    const { page, pane } = opened()
    page.keys.value = kept('ark_2')
    await settle()
    answer([{ id: FLASH, retiring: false }])
    await settle()
    expect(pane.models.map((m) => m.id)).toEqual([NEW])
  })
})
