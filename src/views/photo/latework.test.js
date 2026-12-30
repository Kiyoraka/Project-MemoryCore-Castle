import { beforeEach, expect, it, vi } from 'vitest'
import { createRenderer, h, nextTick, shallowRef, ssrContextKey } from 'vue'

vi.mock('../../api/castle.js', async (original) => Object.fromEntries(Object.keys(await original()).map((name) => [name, vi.fn(async () => null)])))
const context = () => new Proxy({ getImageData: (x, y, w, h) => ({ data: new Uint8ClampedArray(w * h * 4).fill(200), width: w, height: h }), createImageData: (w, h) => ({ data: new Uint8ClampedArray(w * h * 4), width: w, height: h }) }, { get: (t, k) => t[k] ?? (() => ({ addColorStop() {} })), set: () => true })
const element = () => ({ width: 10, height: 10, getContext: context, toDataURL: () => 'data:image/png;base64,BB==' })
vi.stubGlobal('window', { addEventListener() {}, removeEventListener() {}, devicePixelRatio: 1 })
vi.stubGlobal('document', { createElement: element, addEventListener() {}, removeEventListener() {} })
vi.stubGlobal('ResizeObserver', class { observe() {} disconnect() {} })
vi.stubGlobal('ImageData', class { constructor(data, width, height) { Object.assign(this, { data, width, height }) } })
vi.stubGlobal('requestAnimationFrame', () => 0)
vi.stubGlobal('cancelAnimationFrame', () => {})
vi.stubGlobal('Image', class { naturalWidth = 10; naturalHeight = 10; width = 10; height = 10; set src(_) { queueMicrotask(() => this.onload?.()) } decode() { return Promise.resolve() } })
const { default: PhotoCanvas } = await import('./PhotoCanvas.vue')

// The canvas's own state with nothing drawn: there is no DOM library here.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, remove() {}, parentNode: () => null, nextSibling: () => null })
const docOf = (opened) => ({ opened, width: 10, height: 10, selection: null, layers: [{ id: 'same', name: 'Layer', kind: 'image', x: 0, y: 0, visible: true, opacity: 1, png: `data:image/png;base64,A${opened}==` }] })

const doc = shallowRef(null)
const changed = vi.fn()
const problem = vi.fn()
let canvas
beforeEach(() => {
  changed.mockClear()
  problem.mockClear()
  doc.value = docOf(1)
  const kept = shallowRef(null)
  const Canvas = { ...PhotoCanvas, render: () => null }
  createApp({ setup: () => () => h(Canvas, { ref: kept, doc: doc.value, selectedId: 'same', tool: 'spotHeal', brush: { size: 2, hardness: 1, opacity: 1 }, onChange: changed, onProblem: problem }) })
    .provide(ssrContextKey, {})
    .mount({})
  canvas = kept.value.$.setupState
})

const path = (tool) => ({ points: [[5, 5], [6, 6]], tool })
const works = [
  ['a retouch', () => canvas.runRetouch(path('spotHeal'))],
  ['a quick selection', () => canvas.runQuickSelect(path('quickSelect'))],
  ['an object selection', () => canvas.runObjectSelect({ x: 1, y: 1, w: 8, h: 8 })],
  ['a patch', () => ((canvas.patchSel = { points: [[1, 1], [8, 1], [8, 8]] }), canvas.runPatch(1, 1))],
  ['a heal', () => ((canvas.healSource = { x: 1, y: 1 }), (canvas.healPath = path('heal')), canvas.endHeal())],
]

it.each(works)('%s begun on one picture never lands on the next, though its layer has the same id', async (_, start) => {
  const work = start()
  doc.value = docOf(2)
  await nextTick()
  await work
  expect(changed).not.toHaveBeenCalled()
  expect(problem).toHaveBeenCalledWith(expect.stringContaining('Another picture was opened'))
})

it.each(works.filter(([name]) => name !== 'an object selection'))('%s is made on its own picture', async (_, start) => {
  await start()
  expect(problem).not.toHaveBeenCalled()
  expect(changed).toHaveBeenCalledOnce()
})
