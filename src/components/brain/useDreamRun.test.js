import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'

const api = vi.hoisted(() => ({ realityStoryBeat: vi.fn(), realityStoryPlay: vi.fn(), realityStoryRuns: vi.fn(), brainState: vi.fn(), brainUse: vi.fn(), onBrainChanged: vi.fn() }))
vi.mock('../../api/castle.js', () => api)
const { useDreamRun } = await import('./useDreamRun.js')

const state = (over = {}) => ref({ notReady: null, choice: { reality: ['codex'] }, cards: [{ kind: 'codex', label: 'Codex', problem: null }], ...over })
const world = { id: 'sky-kingdom', name: 'Sky Kingdom', scenes: [] }
let said
const dream = (s = state()) => useDreamRun((w) => said.push(w), { state: s })

beforeEach(() => {
  said = []
  vi.resetAllMocks()
})

describe("a dream brain's own run", () => {
  it('is offered only with Reality on, a house open and the brain able to answer', () => {
    expect(dream().teller.value).toBe('Codex')
    expect(dream(state({ choice: { reality: [] } })).teller.value).toBe('')
    expect(dream(state({ notReady: { message: 'x' } })).teller.value).toBe('')
    expect(dream(state({ cards: [{ kind: 'codex', label: 'Codex', problem: 'Codex is not installed.' }] })).teller.value).toBe('')
    expect(dream(ref(null)).teller.value).toBe('')
  })

  it('begins a new run, then sends each choice to the same one', async () => {
    const d = dream()
    api.realityStoryPlay.mockResolvedValue({ visit: 'sky-kingdom/1', card: { beat: 1 } })
    const shown = await d.open(world, null)
    expect(shown.id).not.toBe('sky-kingdom')
    await vi.waitFor(() => expect(d.card.value).toEqual({ beat: 1 }))
    expect(await d.say('2')).toBe(true)
    expect(api.realityStoryPlay.mock.calls).toEqual([['sky-kingdom', null, ''], ['sky-kingdom', 'sky-kingdom/1', '2']])
  })

  it('opens an old run at its newest beat without asking the brain', async () => {
    const d = dream()
    api.realityStoryBeat.mockResolvedValue({ beat: 4 })
    await d.open(world, 'sky-kingdom/1')
    expect(d.card.value).toEqual({ beat: 4 })
    expect(api.realityStoryPlay).not.toHaveBeenCalled()
  })

  it('never puts a late beat on another stage, and one beat is written at a time', async () => {
    const d = dream()
    let done
    api.realityStoryPlay.mockReturnValue(new Promise((r) => (done = r)))
    await d.open(world, null)
    expect(await d.say('1')).toBe(false)
    expect(api.realityStoryPlay).toHaveBeenCalledTimes(1)
    expect(said.at(-1)).toContain('still writing')
    d.leave()
    done({ visit: 'sky-kingdom/1', card: { beat: 1 } })
    await vi.waitFor(() => expect(d.busy.value).toBe(false))
    expect([d.run.value, d.card.value]).toEqual([null, null])
  })

  it('begins no new run while the last beat is still being written', async () => {
    const d = dream()
    let done
    api.realityStoryPlay.mockReturnValueOnce(new Promise((r) => (done = r)))
    await d.open(world, null)
    d.leave()
    expect(await d.open(world, null)).toBeNull()
    expect(said.at(-1)).toContain('Begin the new run')
    expect(d.run.value).toBeNull()
    done({ visit: 'sky-kingdom/1', card: { beat: 1 } })
    await vi.waitFor(() => expect(d.busy.value).toBe(false))
    expect(said.at(-1)).toBe('')
    api.realityStoryPlay.mockResolvedValue({ visit: 'sky-kingdom/2', card: { beat: 1 } })
    expect(await d.open(world, null)).not.toBeNull()
    await vi.waitFor(() => expect(d.card.value).toEqual({ beat: 1 }))
  })

  it('clears its "still writing" once the beat is there', async () => {
    const d = dream()
    let done
    api.realityStoryPlay.mockReturnValue(new Promise((r) => (done = r)))
    await d.open(world, null)
    d.say('1')
    expect(said.at(-1)).toContain('still writing')
    done({ visit: 'sky-kingdom/1', card: { beat: 1 } })
    await vi.waitFor(() => expect(said.at(-1)).toBe(''))
  })

  it('says why a beat failed and stays where it was', async () => {
    const d = dream()
    api.realityStoryBeat.mockResolvedValue({ beat: 4 })
    await d.open(world, 'sky-kingdom/1')
    api.realityStoryPlay.mockRejectedValue('The beat came broken twice.')
    expect(await d.say('1')).toBe(false)
    expect(said.at(-1)).toContain('broken twice')
    expect([d.card.value, d.busy.value]).toEqual([{ beat: 4 }, false])
  })
})
