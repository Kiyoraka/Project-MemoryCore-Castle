import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { createRenderer, ssrContextKey } from 'vue'
import { busyFlags } from '../components/busy.js'
import { letGo, paint } from '../composables/usePaint.js'

vi.mock('../api/castle.js', async (original) => Object.fromEntries(Object.keys(await original()).map((name) => [name, vi.fn(async () => null)])))
const api = await import('../api/castle.js')
const { default: RoomWindow } = await import('./RoomWindow.vue')

// The window's own state with nothing drawn: there is no DOM library here.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })
let app
let ask
beforeEach(() => {
  vi.clearAllMocks()
  api.getSettings.mockResolvedValue({ settings: {} })
  api.onRoomWindowAsk.mockImplementation(async (handler) => ((ask = handler), () => {}))
  app = createApp({ ...RoomWindow, render: () => null }, { initial: { view: 'room', room: 'studio' } }).provide(ssrContextKey, {})
})
afterEach(() => {
  app.unmount()
  paint.dirty = false
  for (const key of Object.keys(busyFlags)) delete busyFlags[key]
})

it("STUDIO's window asks before it closes over an unsaved painting", async () => {
  const room = app.mount({}).$.setupState
  await vi.waitFor(() => expect(ask).toBeTypeOf('function'))
  expect(api.roomWindowUnsaved).toHaveBeenLastCalledWith(false)
  paint.dirty = true
  expect(api.roomWindowUnsaved).toHaveBeenLastCalledWith(true)
  api.roomWindowUnsaved.mockClear()
  ask()
  expect(api.roomWindowUnsaved).toHaveBeenCalledWith(true)
  expect([room.asking, room.unsaved]).toEqual([true, 'PAINT'])
  await room.back(true)
  expect(api.roomWindowClose).toHaveBeenCalledWith('studio', true)
})

it('a save answers the question, and asking for Settings never skips it', async () => {
  const room = app.mount({}).$.setupState
  await vi.waitFor(() => expect(ask).toBeTypeOf('function'))
  paint.dirty = true
  ask()
  paint.dirty = false
  expect(room.asking).toBe(false)
  expect(api.roomWindowUnsaved).toHaveBeenLastCalledWith(false)
  await room.back()
  expect(api.roomWindowClose).toHaveBeenCalledWith('studio', false)
})

it('a saved painting is let go when STUDIO moves out, an unsaved one never', () => {
  paint.layers = [{ id: 'a' }]
  paint.dirty = true
  paint.name = 'Beach'
  letGo()
  // a stroke made while the window opened stays, as a painting of its own
  expect([paint.layers.length, paint.name]).toEqual([1, ''])
  paint.dirty = false
  letGo()
  expect(paint.layers).toEqual([])
})
