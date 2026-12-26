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

function page(start = 'A', shown = ref(true)) {
  const folder = ref(start)
  const p = effectScope().run(() => useReality(() => folder.value, () => shown.value))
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

describe('merging into the branch checked out now', () => {
  const work = (over) => dream('dream/a', { base: 'main', into: 'main', ...over })
  async function opened(over, shown) {
    lists.A = [work(over)]
    const p = page('A', shown)
    await p.read()
    await settle()
    return p
  }

  it('names the branch it merges into, and is off with a reason when there is none', async () => {
    const { mergeOffer } = await import('./useReality.js')
    expect(mergeOffer(work())).toEqual({ label: 'Merge into main', off: '', ask: '' })
    expect(mergeOffer(work({ base: '' }))).toEqual({ label: 'Merge into main', off: '', ask: '' })
    expect(mergeOffer(work({ into: 'side' })).ask).toMatch(/began from main.*side is checked out/)
    expect(mergeOffer(work({ into: '' })).off).toMatch(/no branch is checked out/)
    expect(mergeOffer(dream('dream/a'))).toEqual({ label: 'Merge', off: '', ask: '' }) // today's answer has neither
  })

  it('merges at once into the branch it began from', async () => {
    const p = await opened()
    await p.decide(true)
    expect(api.realityDecide.mock.calls).toEqual([['A', 'dream/a', true, 'main']])
  })

  it("still merges with today's answer", async () => {
    lists.A = [dream('dream/a')]
    const p = page()
    await p.read()
    await p.decide(true)
    expect(api.realityDecide.mock.calls).toEqual([['A', 'dream/a', true, '']])
  })

  it('only asks on the first press when the branch is another, and asks again if it changes once more', async () => {
    const p = await opened({ into: 'side' })
    await p.decide(true)
    expect([api.realityDecide.mock.calls.length, p.asked.value]).toEqual([0, true])
    lists.A = [work({ into: 'third' })]
    await p.read()
    await settle()
    await p.decide(true)
    // the second half of a double-click is no answer
    await p.decide(true)
    expect(api.realityDecide).not.toHaveBeenCalled()
    const { READ_MS } = await import('./useReality.js')
    const later = vi.spyOn(Date, 'now').mockReturnValue(Date.now() + READ_MS)
    await p.decide(true)
    later.mockRestore()
    expect(api.realityDecide.mock.calls).toEqual([['A', 'dream/a', true, 'third']])
  })

  it('forgets the first press on a switch of project', async () => {
    const p = await opened({ into: 'side' })
    lists.B = lists.A
    await p.decide(true)
    await p.go('B')
    expect(p.asked.value).toBe(false)
    await p.decide(true)
    expect(api.realityDecide).not.toHaveBeenCalled()
  })

  it('stays where the member went while a merge ran', async () => {
    const p = await opened()
    let end
    api.realityDecide.mockImplementation(() => new Promise((resolve) => (end = resolve)))
    const merging = p.decide(true)
    p.branch.value = ''
    end()
    await merging
    expect(p.branch.value).toBe('')
  })

  it('does not put an older list over a newer one', async () => {
    const p = await opened()
    const answers = []
    api.realityList.mockImplementation(() => new Promise((resolve) => answers.push(resolve)))
    const [older, newer] = [p.read(), p.read()]
    answers[1]([work({ into: 'new' })])
    await newer
    answers[0]([work({ into: 'old' })])
    await older
    expect(p.works.value[0].into).toBe('new')
  })

  it('does not merge with no branch checked out', async () => {
    const p = await opened({ into: '' })
    await p.decide(true)
    expect(api.realityDecide).not.toHaveBeenCalled()
  })

  it('shows why a merge was refused, then reads the list again', async () => {
    const p = await opened()
    api.realityDecide.mockImplementation(async () => {
      lists.A = [work({ into: 'side' })]
      throw 'The branch checked out has changed.'
    })
    await p.decide(true)
    expect([p.problem.value, p.offer.value.label]).toEqual(['The branch checked out has changed.', 'Merge into side'])
  })

  it('reads the list again when the page comes back into sight', async () => {
    const shown = ref(true)
    const p = await opened({}, shown)
    shown.value = false
    await settle()
    lists.A = [work({ into: 'side' })]
    shown.value = true
    await settle()
    expect(p.offer.value.label).toBe('Merge into side')
  })

  it('looks again when the window is returned to, and stops when the page goes', async () => {
    const { onReturn } = await import('./useReality.js')
    const [win, doc, look] = [new EventTarget(), Object.assign(new EventTarget(), { visibilityState: 'visible' }), vi.fn()]
    const off = onReturn(look, win, doc)
    win.dispatchEvent(new Event('focus'))
    doc.dispatchEvent(new Event('visibilitychange'))
    doc.visibilityState = 'hidden'
    doc.dispatchEvent(new Event('visibilitychange'))
    off()
    win.dispatchEvent(new Event('focus'))
    expect(look).toHaveBeenCalledTimes(2)
  })
})
