import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createRenderer, nextTick, ssrContextKey } from 'vue'

vi.mock('../../api/castle.js', async (original) => Object.fromEntries(Object.keys(await original()).map((name) => [name, vi.fn(async () => null)])))
const api = await import('../../api/castle.js')
const { default: PhotoView } = await import('../PhotoView.vue')
const { savedLine } = await import('../../components/savedname.js')

// The room's own state with nothing drawn: there is no DOM library here.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })
const layer = (id) => ({ id, name: id, kind: 'image', x: 0, y: 0, width: 10, height: 10, visible: true, opacity: 1 })
const kept = (id) => ({ doc: { width: 10, height: 10, layers: [layer(id)] }, layers: [{ id, png: 'data:image/png;base64,AA==' }] })

function opened() {
  vi.stubGlobal('window', { addEventListener() {}, removeEventListener() {} })
  const room = createApp({ ...PhotoView, render: () => null }).provide(ssrContextKey, {}).mount({}).$.setupState
  room.canvas = { cancelTransform() {}, resetView() {}, endQuickMask() {}, layerPngBase64: async () => 'AA==' }
  return room
}

describe('saving a picture under a name', () => {
  beforeEach(() => vi.clearAllMocks())

  it('tells the core which kept picture this is, and only then', async () => {
    const room = opened()
    api.photoLoad.mockResolvedValue(kept('a'))
    api.photoSave.mockImplementation(async ({ name }) => ({ name: name === 'Beach' ? 'Beach' : `${name} 2` }))
    await room.openRecent({ name: 'Beach' })
    await room.save()
    expect(api.photoSave).toHaveBeenLastCalledWith(expect.objectContaining({ name: 'Beach', was: 'Beach' }))
    // a new picture was never kept: the core gives it a number, and from then on it is that one
    room.startDoc(kept('b').doc, 'صورة')
    await room.save()
    expect(api.photoSave).toHaveBeenLastCalledWith(expect.objectContaining({ name: 'صورة', was: '' }))
    expect(room.name).toBe('صورة 2')
    expect(room.notice).toContain('another picture')
    await room.save()
    expect(api.photoSave).toHaveBeenLastCalledWith(expect.objectContaining({ name: 'صورة 2', was: 'صورة 2' }))
  })

  it('never gives its name to a picture opened while it saved', async () => {
    const room = opened()
    let done
    api.photoSave.mockReturnValue(new Promise((resolve) => (done = resolve)))
    room.startDoc(kept('a').doc, 'First')
    const saving = room.save()
    await nextTick()
    room.startDoc(kept('b').doc, 'Second')
    room.dirty = true
    done({ name: 'First' })
    await saving
    expect([room.name, room.savedAs.name, room.dirty]).toEqual(['Second', '', true])
  })
})

it('says when a number was added, and only then', () => {
  expect(savedLine('Untitled', 'Untitled 2', 'picture')).toBe('Saved as "Untitled 2", because another picture has that name.')
  for (const [asked, kept] of [['Beach', 'Beach'], ['a/b', 'ab'], ['beach 2', 'Beach 2'], ['Trip 2026', 'Trip 2026']]) expect(savedLine(asked, kept, 'picture')).toBe(`Saved as "${kept}".`)
})
