import { beforeEach, describe, expect, it, vi } from 'vitest'
import { effectScope, nextTick, ref } from 'vue'

const api = vi.hoisted(() => ({ onRealityWork: vi.fn(), realityChanges: vi.fn(), realityDecide: vi.fn(), realityList: vi.fn(), realitySaveAgain: vi.fn(), realityStart: vi.fn(), realityStop: vi.fn() }))
vi.mock('../../api/castle.js', () => api)
let useReality

const settle = () => new Promise((r) => setTimeout(r))
const later = () => {
  let done, fail
  const promise = new Promise((a, b) => ((done = a), (fail = b)))
  return { promise, done, fail }
}
const dream = (branch, over = {}) => ({ branch, task: branch, steps: [], state: 'waiting', account: 'did it', ...over })
const CHANGES = { files: [], diff: 'A-DIFF' }
let lists // folder -> its dreams

function page(start = 'A') {
  const folder = ref(start)
  const p = effectScope().run(() => useReality(() => folder.value))
  const go = async (to) => {
    folder.value = to
    await settle()
  }
  return { ...p, folder, go }
}

beforeEach(async () => {
  vi.resetAllMocks()
  vi.resetModules()
  ;({ useReality } = await import('./useReality.js'))
  lists = { A: [], B: [] }
  api.realityList.mockImplementation(async (f) => lists[f])
  api.realityChanges.mockResolvedValue(CHANGES)
})

describe('Reality keeps each project to itself', () => {
  it('keeps a draft with its project', async () => {
    const p = page()
    p.task.value = 'fix the cart'
    await p.go('B')
    expect(p.task.value).toBe('')
    p.task.value = 'write docs'
    await p.go('A')
    expect(p.task.value).toBe('fix the cart')
    await p.go('B')
    expect(p.task.value).toBe('write docs')
  })

  it('still has the draft after the tab was closed and opened', () => {
    page().task.value = 'fix the cart'
    expect(page().task.value).toBe('fix the cart')
    expect(page('B').task.value).toBe('')
  })

  it('clears only the draft it started, also when the member has moved on', async () => {
    const p = page()
    const made = later()
    api.realityStart.mockReturnValue(made.promise)
    p.task.value = 'fix the cart'
    p.start()
    await p.go('B')
    p.task.value = 'write docs'
    expect(p.busy.value).toBe('')
    made.done(dream('dream/a'))
    await settle()
    expect([p.task.value, p.branch.value || '']).toEqual(['write docs', ''])
    await p.go('A')
    expect(p.task.value).toBe('')
  })

  it('closes the open diff and a pressed-once Drop on a switch', async () => {
    lists.A = [dream('dream/a')]
    const p = page()
    await p.read()
    await settle()
    p.diff.value = 'A-DIFF'
    p.asking.value = true
    await p.go('B')
    expect([p.diff.value, p.asking.value, p.changes.value, p.work.value]).toEqual([null, false, null, null])
  })

  it('keeps a problem line with its project, also a late one', async () => {
    const p = page()
    const made = later()
    api.realityStart.mockReturnValue(made.promise)
    p.task.value = 'fix the cart'
    p.start()
    await p.go('B')
    made.fail('Codex is not installed.')
    await settle()
    expect(p.problem.value).toBe('')
    await p.go('A')
    expect(p.problem.value).toBe('Codex is not installed.')
  })

  it('drops a list that arrives after the switch', async () => {
    const old = later()
    api.realityList.mockImplementation((f) => (f === 'A' ? old.promise : Promise.resolve([])))
    const p = page()
    p.read()
    await p.go('B')
    old.done([dream('dream/a')])
    await settle()
    expect(p.works.value).toEqual([])
  })

  it('drops changes that arrive after the switch, even for a branch of the same name', async () => {
    lists.A = [dream('dream/same')]
    lists.B = [dream('dream/same')]
    const old = later()
    api.realityChanges.mockImplementation((f) => (f === 'A' ? old.promise : Promise.resolve({ files: [], diff: 'B-DIFF' })))
    const p = page()
    await p.read()
    await nextTick()
    await p.go('B')
    old.done(CHANGES)
    await settle()
    expect(p.changes.value?.diff).toBe('B-DIFF')
  })

  it('leaves the other project alone when a merge ends late', async () => {
    lists.A = [dream('dream/a')]
    lists.B = [dream('dream/b1'), dream('dream/b2')]
    const merged = later()
    api.realityDecide.mockReturnValue(merged.promise)
    const p = page()
    await p.read()
    p.decide(true)
    await p.go('B')
    p.branch.value = 'dream/b1'
    merged.done()
    await settle()
    expect(p.branch.value).toBe('dream/b1')
  })

  it('stays where the member went while a merge ran', async () => {
    lists.A = [dream('dream/a')]
    const merged = later()
    api.realityDecide.mockReturnValue(merged.promise)
    const p = page()
    await p.read()
    p.decide(true)
    p.branch.value = ''
    merged.done()
    await settle()
    expect(p.branch.value).toBe('')
  })

  it('does not put an older list over a newer one', async () => {
    const p = page()
    const [older, newer] = [later(), later()]
    api.realityList.mockReturnValueOnce(older.promise).mockReturnValueOnce(newer.promise)
    const both = [p.read(), p.read()]
    newer.done([dream('dream/new')])
    await both[1]
    older.done([dream('dream/old')])
    await both[0]
    expect(p.works.value.map((w) => w.branch)).toEqual(['dream/new'])
  })

  it('shows the kept draft again, and a late event leaves the new task form alone', async () => {
    lists.A = [dream('dream/a')]
    const p = page()
    await p.read()
    p.branch.value = ''
    p.task.value = 'next thing'
    await p.read()
    expect(p.branch.value).toBe('')
    await p.go('B')
    await p.go('A')
    expect([p.branch.value, p.task.value]).toEqual(['', 'next thing'])
  })
})

describe('work that could not be saved', () => {
  const unsaved = dream('dream/a', { state: 'unsaved', account: 'The disk is full.\nI fixed the cart.' })

  it('is saved again on request, then shows as done with its changes', async () => {
    lists.A = [unsaved]
    const p = page()
    await p.read()
    await settle()
    expect(api.realityChanges).not.toHaveBeenCalled()
    api.realitySaveAgain.mockImplementation(async () => (lists.A = [dream('dream/a')]))
    await p.saveAgain()
    await settle()
    expect(api.realitySaveAgain.mock.calls).toEqual([['A', 'dream/a']])
    expect([p.work.value.state, p.branch.value, p.changes.value]).toEqual(['waiting', 'dream/a', CHANGES])
  })

  it('says why saving failed again and reads the list again', async () => {
    lists.A = [unsaved]
    const p = page()
    await p.read()
    api.realitySaveAgain.mockImplementation(async () => {
      lists.A = [{ ...unsaved, account: 'Still no room.' }]
      throw 'Still no room.'
    })
    await p.saveAgain()
    expect([p.problem.value, p.work.value.account, p.busy.value]).toEqual(['Still no room.', 'Still no room.', ''])
  })
})
