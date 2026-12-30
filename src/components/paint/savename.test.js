import { expect, it, vi } from 'vitest'
import { createRenderer, ssrContextKey } from 'vue'

vi.mock('../../api/castle.js', async (original) => Object.fromEntries(Object.keys(await original()).map((name) => [name, vi.fn(async () => null)])))
const canvas = () => ({ getContext: () => ({ fillRect() {}, drawImage() {} }), toDataURL: () => 'data:image/png;base64,AA==' })
vi.stubGlobal('document', { createElement: canvas, addEventListener() {}, removeEventListener() {} })
vi.stubGlobal('window', { addEventListener() {}, removeEventListener() {} })
vi.stubGlobal('ResizeObserver', class { observe() {} disconnect() {} })
const api = await import('../../api/castle.js')
const { default: PaintRoom } = await import('./PaintRoom.vue')
const { paint } = await import('../../composables/usePaint.js')

const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })

it('saves a new painting beside another of its name, and a stroke made meanwhile stays unsaved', async () => {
  const room = createApp({ ...PaintRoom, render: () => null }).provide(ssrContextKey, {}).mount({}).$.setupState
  room.saveName = 'Moon'
  api.paintSave.mockImplementation(async () => {
    paint.dirty = true
    return 'Moon 2'
  })
  await room.save()
  expect(room.problem).toBe('')
  expect(api.paintSave).toHaveBeenLastCalledWith(expect.objectContaining({ name: 'Moon', was: '' }))
  expect(room.status).toContain('another painting')
  expect(paint.dirty).toBe(true)
  // unsaved until it is kept, so nothing closes over a save on its way
  api.paintSave.mockImplementation(async () => {
    expect(paint.dirty).toBeTruthy()
    return 'Moon 2'
  })
  await room.save()
  expect(api.paintSave).toHaveBeenLastCalledWith(expect.objectContaining({ name: 'Moon 2', was: 'Moon 2' }))
  expect(paint.dirty).toBe(false)
  api.paintSave.mockRejectedValue('The painting could not be saved.')
  await room.save()
  expect([paint.dirty, paint.saving, room.problem]).toEqual([true, false, 'The painting could not be saved.'])
})

it('does not save while another painting is on its way in', async () => {
  const room = createApp({ ...PaintRoom, render: () => null }).provide(ssrContextKey, {}).mount({}).$.setupState
  let come
  api.paintOpen.mockReturnValue(new Promise((resolve) => (come = resolve)))
  const opened = room.openOne('Sea')
  api.paintSave.mockClear()
  await room.save()
  expect(api.paintSave).not.toHaveBeenCalled()
  come(null)
  await opened
  expect(room.loading).toBe(false)
})
