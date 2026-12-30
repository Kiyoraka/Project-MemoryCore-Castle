import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createRenderer, nextTick, ref, ssrContextKey } from 'vue'
import { busyFlags, busyNow, busyTimes, reportBusy, unsavedRooms } from '../components/busy.js'
import { mayUpdateByItself } from '../components/autoupdate.js'
import { hearBusy, sayBusy, windowGone } from '../rooms/windowbusy.js'
import { useUnsaved } from './useUnsaved.js'

vi.mock('../api/castle.js', async (original) => Object.fromEntries(Object.keys(await original()).map((name) => [name, vi.fn(async () => null)])))
vi.mock('@tauri-apps/api/webview', () => ({ getCurrentWebview: () => ({ onDragDropEvent: async () => () => {} }) }))

afterEach(() => {
  for (const key of Object.keys(busyFlags)) delete busyFlags[key]
  vi.useRealTimers()
})

const mayUpdate = () => mayUpdateByItself({ status: { available: '9.9.9', canInstall: true }, on: true, busy: busyNow().busy, quietSince: 0 })

// The room's own state with nothing drawn: there is no DOM library here.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })
const setup = (view, props) => {
  const app = createApp({ ...view, render: () => null }, props).provide(ssrContextKey, {})
  return { room: app.mount({}).$.setupState, app }
}
beforeEach(() => vi.stubGlobal('window', { addEventListener() {}, removeEventListener() {} }))

// whole rooms are loaded here, which takes long on a machine that builds beside it
describe('unsaved work holds an update back', { timeout: 30000 }, () => {
  it('while it is there, and lets go after a save', () => {
    const dirty = ref(false)
    useUnsaved('photo', dirty)
    expect(mayUpdate()).toBe(true)
    dirty.value = true
    expect(mayUpdate()).toBe(false)
    dirty.value = false
    expect(mayUpdate()).toBe(true)
  })

  it('goes with its room', () => {
    const { app } = setup({ setup: () => (useUnsaved('music', ref(true)), {}) })
    expect(mayUpdate()).toBe(false)
    app.unmount()
    expect(mayUpdate()).toBe(true)
  })

  it('PAINT says so', async () => {
    const { paint } = await import('./usePaint.js')
    paint.dirty = true
    expect(busyNow().reasons).toEqual(['unsaved:paint'])
    paint.dirty = false
    expect(mayUpdate()).toBe(true)
  })

  it('PHOTO says so', async () => {
    const { room } = setup((await import('../views/PhotoView.vue')).default)
    room.dirty = true
    expect(busyNow().reasons).toContain('unsaved:photo')
    room.dirty = false
    expect(busyNow().reasons).not.toContain('unsaved:photo')
  })

  it('MUSIC says so, and a song just opened is no work', async () => {
    const { room } = setup((await import('../views/MusicStudioView.vue')).default)
    room.act('draft.set', { lyrics: 'new words' })
    expect(busyNow().reasons).toContain('unsaved:music')
    room.act('song.new', {})
    expect(busyNow().reasons).not.toContain('unsaved:music')
  })

  it('SCRIPTORIUM says so', async () => {
    const told = []
    const { room } = setup((await import('../scriptorium/ScriptoriumRoom.vue')).default, { api: {}, onUnsaved: (on) => told.push(on) })
    room.files.d1 = { title: 'Letter', dirty: true }
    room.files.d1.dirty = false
    expect(told).toEqual([true, false])
    const { room: view } = setup((await import('../views/ScriptoriumView.vue')).default)
    view.unsaved = true
    expect(busyNow().reasons).toContain('unsaved:scriptorium')
    view.unsaved = false
    expect(busyNow().reasons).not.toContain('unsaved:scriptorium')
  })

  it('Update now names what would be lost, and goes on at the second press', async () => {
    const api = await import('../api/castle.js')
    const { room } = setup((await import('../components/UpdateChip.vue')).default)
    reportBusy('unsaved:photo', true)
    room.pressUpdate()
    expect([room.sure, room.unsaved]).toEqual([true, 'PHOTO'])
    expect(api.updateInstall).not.toHaveBeenCalled()
    // work begun in another room while the update came down asks again
    api.updateDownload.mockImplementationOnce(async () => reportBusy('unsaved:music', true))
    room.pressUpdate()
    await vi.waitFor(() => expect(room.step).toBe(''))
    expect([api.updateInstall.mock.calls.length, room.sure, room.unsaved]).toEqual([0, true, 'MUSIC, PHOTO'])
    room.pressUpdate()
    await vi.waitFor(() => expect(api.updateInstall).toHaveBeenCalledOnce())
  })
})

describe('the rooms named to the member', () => {
  it('each once, from Castle and from their own windows', () => {
    expect(unsavedRooms(['chat:main:1', 'unsaved:photo', 'unsaved:paint', 'window:studio:unsaved:paint'])).toEqual(['PAINT', 'PHOTO'])
    expect(unsavedRooms([])).toEqual([])
  })
})

describe('a room in a window of its own', () => {
  it('says what is at work there at every change, and again every few seconds', async () => {
    vi.useFakeTimers()
    const said = []
    const stop = sayBusy('studio', (state) => said.push(state), 1000)
    reportBusy('unsaved:paint', true)
    await nextTick()
    expect(said.at(-1)).toMatchObject({ room: 'studio', reasons: ['unsaved:paint'] })
    const before = said.length
    vi.advanceTimersByTime(1000)
    expect(said.length).toBe(before + 1)
    stop()
    vi.advanceTimersByTime(5000)
    expect(said.length).toBe(before + 1)
  })

  it('counts in the main window until it is done or the room is back', () => {
    hearBusy({ room: 'studio', reasons: ['unsaved:paint'], lastInput: 0 })
    hearBusy({ room: 'dev', reasons: ['chat:dev:1'], lastInput: 0 })
    expect(mayUpdate()).toBe(false)
    hearBusy({ room: 'studio', reasons: [], lastInput: 0 })
    expect(busyNow().reasons).toEqual(['window:dev:chat:dev:1'])
    windowGone('dev')
    expect(busyNow().busy).toBe(false)
  })

  it('a key pressed there is a key pressed in Castle', () => {
    const at = Date.now() + 5000
    hearBusy({ room: 'chat', reasons: [], lastInput: at })
    expect(busyTimes.lastInput).toBe(at)
    hearBusy({ room: 'chat', reasons: [], lastInput: at - 9000 })
    expect(busyTimes.lastInput).toBe(at)
  })
})
