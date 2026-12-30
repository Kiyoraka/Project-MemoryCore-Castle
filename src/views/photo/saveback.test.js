import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createRenderer, ssrContextKey } from 'vue'

vi.mock('../../api/castle.js', async (original) => Object.fromEntries(Object.keys(await original()).map((name) => [name, vi.fn(async () => null)])))
const api = await import('../../api/castle.js')
const { default: PhotoView } = await import('../PhotoView.vue')

// The room's own state with nothing drawn: there is no DOM library here.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })
const docOf = (id) => ({ width: 10, height: 10, layers: [{ id, name: id, kind: 'image', x: 0, y: 0, visible: true, opacity: 1, png: 'data:image/png;base64,AA==' }] })
const later = () => { let done; const promise = new Promise((resolve) => (done = resolve)); return { promise, done } }

let room
beforeEach(() => {
  vi.clearAllMocks()
  api.photoSaveBack.mockResolvedValue(null)
  api.photoRead.mockImplementation(async (path) => {
    if (path.includes('gone')) throw 'That picture is gone.'
    return { png: 'data:image/png;base64,AA==', width: 10, height: 10, name: path.replace(/^.*\//, '') }
  })
  vi.stubGlobal('window', { addEventListener() {}, removeEventListener() {} })
  vi.stubGlobal('Image', class { naturalWidth = 10; naturalHeight = 10; set src(_) { queueMicrotask(() => this.onload()) } })
  vi.stubGlobal('document', { createElement: () => ({ getContext: () => ({ drawImage() {} }) }) })
  room = createApp({ ...PhotoView, render: () => null }).provide(ssrContextKey, {}).mount({}).$.setupState
  room.canvas = { cancelTransform() {}, resetView() {}, endQuickMask() {}, setPreview() {}, selectionMask: async () => null, flattenBase64: vi.fn(async () => 'AA==') }
})
const edit = () => room.commit({ ...room.doc, adjust: { brightness: 5 } }, 'Brighter')

describe('the file Save back writes', () => {
  it('is only ever that of the picture on the canvas', async () => {
    await room.onRequest({ kind: 'open', path: 'D:/p/logo.png', saveBack: true })
    expect([room.name, room.saveBackPath]).toEqual(['logo', 'D:/p/logo.png'])
    // refused because of unsaved work, and gone from the disk: the old picture and its file both stay
    edit()
    await room.onRequest({ kind: 'open', path: 'D:/p/icon.png', saveBack: true })
    expect([room.name, room.saveBackPath]).toEqual(['logo', 'D:/p/logo.png'])
    await room.saveBack()
    await room.onRequest({ kind: 'open', path: 'D:/p/gone.png', saveBack: true })
    expect([room.name, room.saveBackPath, room.problem]).toEqual(['logo', 'D:/p/logo.png', 'That picture is gone.'])
    // one with no file of its own has none to write
    await room.openPath('D:/other.png')
    expect(room.saveBackPath).toBe('')
  })

  it("never gets the picture before it when a terminal's picture does not open", async () => {
    room.startDoc(docOf('mine'), 'Mine')
    await room.onRequest({ kind: 'door', id: 'a1', path: 'D:/p/gone.png', say: 'warmer' })
    expect(api.photoAsk).not.toHaveBeenCalled()
    expect(api.photoSaveBack).not.toHaveBeenCalled()
    expect(api.photoDoorDone).toHaveBeenCalledWith(expect.objectContaining({ ok: false, reason: 'That picture is gone.' }))
    expect(room.asking).toBe(false)
  })

  it('is left alone when another picture is opened while it is prepared', async () => {
    await room.openPath('D:/p/logo.png', 'D:/p/logo.png')
    const image = later()
    room.canvas.flattenBase64 = () => image.promise
    const saving = room.saveBack()
    await room.openPath('D:/p/icon.png', 'D:/p/icon.png')
    image.done('AA==')
    await saving
    expect(api.photoSaveBack).not.toHaveBeenCalled()
  })
})

describe('late work', () => {
  it("never lands on a picture opened meanwhile, the companion's or the room's own", async () => {
    room.startDoc(docOf('a'), 'A')
    const reply = later()
    api.photoAsk.mockReturnValue(reply.promise)
    const asked = room.onAsk('warmer')
    const old = room.doc
    room.styleDialog = { id: 'a', before: old, start: {} }
    room.startDoc(docOf('b'), 'B')
    reply.done({ say: 'Done.', ops: [{ op: 'adjust', values: { warmth: 10 } }] })
    await asked
    room.onCanvasChange({ ...old }, 'Rotated')
    expect(room.styleDialog).toBe(null)
    expect(room.doc.layers[0].id).toBe('b')
    expect([room.dirty, room.pills.length]).toEqual([false, 0])
    expect(room.problem).toContain('Another picture was opened')
    // and on its own picture the same answer is made
    api.photoAsk.mockResolvedValue({ say: 'Done.', ops: [{ op: 'adjust', values: { warmth: 10 } }] })
    await room.onAsk('warmer')
    expect([room.dirty, room.problem]).toEqual([true, ''])
  })

  it('opens the picture asked for last, and never over an edit made while it was read', async () => {
    room.startDoc(docOf('a'), 'A')
    const slow = later()
    api.photoRead.mockReturnValueOnce(slow.promise)
    const first = room.openPath('D:/slow.png')
    await room.openPath('D:/fast.png')
    slow.done({ png: 'data:image/png;base64,AA==', width: 10, height: 10, name: 'slow' })
    await first
    expect([room.name, room.busy]).toEqual(['fast', ''])
    const slower = later()
    api.photoRead.mockReturnValueOnce(slower.promise)
    const second = room.openPath('D:/slow.png')
    edit()
    slower.done({ png: 'data:image/png;base64,AA==', width: 10, height: 10, name: 'slow' })
    await second
    expect([room.name, room.dirty, room.busy]).toEqual(['fast', true, ''])
  })
})
