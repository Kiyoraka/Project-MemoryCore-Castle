import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createRenderer, h, nextTick, provide, ref } from 'vue'

vi.mock('../api/castle.js', () => ({
  dreamAccept: vi.fn(),
  dreamChanges: vi.fn(async () => []),
  dreamNow: vi.fn(),
  dreamUndo: vi.fn(),
  memorySectionCap: vi.fn(),
  memorySectionWake: vi.fn(),
  memoryWeights: vi.fn(),
}))

import { memorySectionWake, memoryWeights } from '../api/castle.js'
import { ROW_STATUS, createRowStatus } from './settings/rowstatus.js'
import { SETTINGS_PAGE } from '../views/settings/settingsPage.js'
import { fileURLToPath } from 'node:url'
import { pageComponent } from './memorycarry.mount.js'

const MemoryCarry = await pageComponent(fileURLToPath(new URL('./MemoryCarry.vue', import.meta.url)))
globalThis.Document ??= class {}
globalThis.ShadowRoot ??= class {}

// A page made of plain objects: only what Vue's renderer asks for (there is no DOM library here).
const node = (tag, text = '') => ({ tag, text, props: {}, children: [], parent: null, value: '', addEventListener(name, fn) { this.props[`dom:${name}`] = fn }, removeEventListener() {}, getRootNode: () => ({}) })
const detach = (child) => child.parent?.children.splice(child.parent.children.indexOf(child), 1)
const { createApp } = createRenderer({
  createElement: (tag) => node(tag),
  createText: (text) => node('#text', text),
  createComment: () => node('#comment'),
  setText: (el, text) => (el.text = text),
  setElementText: (el, text) => (el.children = [node('#text', text)]),
  insert(child, parent, anchor) {
    detach(child)
    child.parent = parent
    const at = anchor ? parent.children.indexOf(anchor) : -1
    parent.children.splice(at < 0 ? parent.children.length : at, 0, child)
  },
  remove: (child) => detach(child),
  parentNode: (el) => el.parent,
  nextSibling: (el) => el.parent?.children[el.parent.children.indexOf(el) + 1] ?? null,
  patchProp: (el, key, _old, value) => (el.props[key] = value),
  setScopeId: () => {},
})

const all = (el, test) => [...(test(el) ? [el] : []), ...el.children.flatMap((c) => all(c, test))]
const words = (el) => (el.tag === '#comment' ? '' : el.text + el.children.map(words).join(''))
const settle = async () => {
  for (let i = 0; i < 10; i++) await new Promise((done) => setTimeout(done))
  await nextTick()
}

const note = (name, more = {}) => ({ kind: 'section', name, tokens: 100, wakes: true, sleeps: false, always: false, cap: null, ...more })
const file = { kind: 'file', name: 'master-memory.md', tokens: 1000, wakes: true }

let refuseSave = ''
async function mount(weights, stored = {}) {
  memoryWeights.mockResolvedValue(weights)
  const settings = ref(stored)
  const rows = createRowStatus()
  const saveRow = vi.fn((row, patch) => rows.run(row, async () => {
    if (refuseSave) throw new Error(refuseSave)
    settings.value = { ...settings.value, ...patch }
    return { settings: settings.value }
  }))
  const root = node('root')
  createApp({ setup() {
    provide(ROW_STATUS, rows)
    provide(SETTINGS_PAGE, { settings, saveRow, rows, locked: ref(false) })
    return () => h(MemoryCarry)
  } }).mount(root)
  await settle()

  const group = (label) => all(root, (e) => e.props['aria-label'] === label && e.props.role === 'group')[0]
  const button = (label, text) => all(group(label), (e) => e.tag === 'button' && words(e) === text)[0]
  const press = async (label, text) => {
    button(label, text).props.onClick()
    await settle()
  }
  const pressed = (label) => words(all(group(label), (e) => e.props['aria-pressed'] === true)[0])
  const field = () => all(root, (e) => e.tag === 'input')[0]
  const type = async (text) => {
    field().value = text
    field().props['dom:input']({ target: field() })
    await nextTick()
    all(root, (e) => e.tag === 'button' && words(e) === 'Save')[0].props.onClick()
    await settle()
  }
  return { root, settings, saveRow, group, press, button, pressed, field, type, text: () => words(root) }
}

beforeEach(() => {
  vi.clearAllMocks()
  refuseSave = ''
})

describe('What your companion carries', () => {
  it('reads as today with the setting off: everything, no number, the whole total', async () => {
    const p = await mount([file, note('Open work')])
    expect(p.pressed('Wake with')).toBe('Everything')
    expect(p.field()).toBeUndefined()
    expect(p.text()).toContain('about 1,100 tokens wake with your companion.')
    expect(p.pressed('Wake of Open work')).toBe('Automatic')
    expect(p.text()).not.toContain('asleep, no room')
  })

  it('saves 8000 when the newest is chosen, then reads the weights again', async () => {
    const p = await mount([file, note('Old work'), note('New work')])
    memoryWeights.mockResolvedValue([file, note('Old work', { wakes: false }), note('New work')])
    await p.press('Wake with', 'The newest notes, up to')
    expect(p.saveRow).toHaveBeenCalledWith('wake-notes', { wakeNoteTokens: 8000 })
    expect(memoryWeights).toHaveBeenCalledTimes(2)
    expect(p.field().value).toBe('8,000')
    expect(p.text()).toContain('about 1,100 tokens wake with your companion.')
    expect(p.text()).toContain('asleep, no room')
    await p.press('Wake with', 'Everything')
    expect(p.saveRow).toHaveBeenLastCalledWith('wake-notes', { wakeNoteTokens: 0 })
  })

  it('saves a changed number, and refuses one out of range with a sentence', async () => {
    const p = await mount([note('Open work')], { wakeNoteTokens: 8000 })
    await p.type('12,000')
    expect(p.saveRow).toHaveBeenCalledWith('wake-notes', { wakeNoteTokens: 12000 })
    await p.type('50')
    expect(p.saveRow).toHaveBeenCalledTimes(1)
    expect(p.text()).toContain('Not saved: Give a whole number of tokens from 1,000 to 100,000.')
    expect(p.field().value).toBe('12,000')
  })

  it('shows why a save was refused and keeps the true value', async () => {
    const p = await mount([note('Open work')])
    refuseSave = 'the disk is full'
    await p.press('Wake with', 'The newest notes, up to')
    expect(p.text()).toContain('Not saved: the disk is full')
    expect(p.pressed('Wake with')).toBe('Everything')
  })

  it('sends each choice and shows the weights that come back', async () => {
    const p = await mount([note('Open work')])
    memorySectionWake.mockResolvedValueOnce([note('Open work', { sleeps: true, wakes: false })])
    await p.press('Wake of Open work', 'Sleeps')
    expect(memorySectionWake).toHaveBeenCalledWith('Open work', 'sleep')
    expect(p.pressed('Wake of Open work')).toBe('Sleeps')
    expect(p.text()).toContain('about 0 tokens wake with your companion.')
  })

  it('goes back to the true choice when a command is refused', async () => {
    const p = await mount([note('Open work')])
    memorySectionWake.mockRejectedValueOnce('No such section.')
    await p.press('Wake of Open work', 'Always wakes')
    expect(p.text()).toContain('No such section.')
    expect(p.pressed('Wake of Open work')).toBe('Automatic')
  })

  it('takes two quick changes in order and ends on the newer one', async () => {
    const p = await mount([note('Open work')])
    let answer
    memorySectionWake.mockImplementationOnce(() => new Promise((done) => (answer = done)))
    memorySectionWake.mockResolvedValueOnce([note('Open work')])
    p.button('Wake of Open work', 'Sleeps').props.onClick()
    await nextTick()
    expect(p.pressed('Wake of Open work')).toBe('Sleeps')
    p.button('Wake of Open work', 'Automatic').props.onClick()
    await settle()
    expect(memorySectionWake).toHaveBeenCalledTimes(1)
    answer([note('Open work', { sleeps: true, wakes: false })])
    await settle()
    expect(memorySectionWake).toHaveBeenLastCalledWith('Open work', 'auto')
    expect(p.pressed('Wake of Open work')).toBe('Automatic')
  })
})
