import { readFileSync } from 'node:fs'
import { describe, expect, it, vi } from 'vitest'
import { entriesOf, keepKey, logWords, meterOf, recently, recentLines, roadWords, saysLimit, windowLabel, windowStops } from './brain.js'

const line = (who, atMs, more = {}) => ({ who, atMs, at: `t${atMs}`, text: `${who} ${atMs}`, ...more })

describe("a brain's talk in Chat", () => {
  it('shows its name on its own bubbles alone, and a voice under the line it speaks', () => {
    const got = entriesOf([line('member', 1), line('companion', 2, { voice: 'D:\\v\\a.mp3', picture: 'D:\\v\\b.png' }), line('mark', 3)], 'Codex')
    expect(got.map((e) => [e.role, e.by ?? null])).toEqual([['member', null], ['companion', 'Codex'], ['voice', null], ['picture', null]])
    expect(got[3].text).toBe('b.png')
    expect(new Set(got.map((e) => e.id)).size).toBe(4)
  })

  it('gives only words and whose they are of HOME, the newest twelve', () => {
    const history = [...Array(20)].map((_, i) => ({ role: i % 2 ? 'companion' : 'member', text: `l${i}`, pictures: ['x'] }))
    history.push({ role: 'work', text: 'Bash: secret' }, { role: 'member', text: ' ' })
    const got = recentLines(history)
    expect(got).toHaveLength(12)
    expect(got.at(-1)).toEqual({ member: false, text: 'l19' })
    expect(JSON.stringify(got)).not.toContain('secret')
  })

  it('says a full share only when the window is known', () => {
    expect(meterOf([line('companion', 1, { tokensIn: 700, tokensOut: 50, ctx: 1000 })])).toEqual({ percent: 75, tokens: 750 })
    expect(meterOf([line('companion', 1, { tokensIn: 700, tokensOut: 50 })])).toEqual({ tokens: 750 })
    expect(meterOf([line('companion', 1)])).toBe(null)
    expect(meterOf([])).toBe(null)
  })
})

describe('the houses', () => {
  it('are one timeline, newest first, in plain words', () => {
    const houses = [
      { brain: { id: 'codex', label: 'Codex' }, log: [{ atMs: 1, kind: 'came', detail: 'gpt-5' }, { atMs: 5, kind: 'turn', detail: '9 s' }] },
      { brain: { id: 'x', label: 'DeepSeek' }, log: [{ atMs: 3, kind: 'left', detail: 'Claude Code' }] },
    ]
    expect(recently(houses).map((r) => `${r.label} ${logWords(r)}`)).toEqual(['Codex answered in 9 s', 'DeepSeek rests; Claude Code answers', 'Codex answers from now on, on gpt-5'])
    expect(logWords({ kind: 'new', detail: 'x' })).toBe('new x')
  })

  it('say where the words go', () => {
    expect(roadWords({ kind: 'engine', leaves: false })).toContain('your own computers')
    expect(roadWords({ kind: 'codex', leaves: true })).toContain('OpenAI')
    expect(roadWords({ kind: 'provider', leaves: true })).toContain('this service')
  })
})

describe("the engine's window", () => {
  it('stops at the model\'s own limit, and dims what this computer cannot hold', () => {
    const info = { stops: [8192, 16384, 32768, 65536, 131072], trained: 40960, reachable: 20000, perToken: 65536 }
    expect(windowStops(info).map((s) => [s.label, s.fits, s.gb])).toEqual([['8k', true, 0.5], ['16k', true, 1], ['32k', false, 2], ['40k', false, 2.5]])
    expect(windowStops(null)).toEqual([])
    expect([windowLabel(1048576), windowLabel(262144)]).toEqual(['1M', '256k'])
  })
})

describe("the main companion's limit", () => {
  it('is its plan\'s own word, never a talk about limits', () => {
    expect(["You've hit your limit · resets 9pm", 'You’ve hit your weekly limit', 'Claude usage limit reached.', "Error: You've hit your usage limit. Try again at 9 PM."].every(saysLimit)).toBe(true)
    expect(['I set the speed limit to 80.', 'What happens when you hit your limit?', `You've hit your limit ${'x'.repeat(400)}`, '', null].some(saysLimit)).toBe(false)
  })
})

describe("a provider's key kept from BRAIN", () => {
  const typed = { provider: { label: 'DeepSeek', base: 'https://api.deepseek.com', model: '' } }

  it('keeps the key for the typed address, then saves what was typed', async () => {
    const calls = []
    const state = await keepKey(typed, 'sk-1', async (...a) => calls.push(['key', ...a]), async (c) => { calls.push(['set', c]); return { choice: c } })
    expect(calls).toEqual([['key', 'https://api.deepseek.com', 'sk-1'], ['set', typed]])
    expect(state.choice).toBe(typed)
  })

  it('saves nothing when the key is refused, and says why a save was refused', async () => {
    const set = vi.fn()
    await expect(keepKey(typed, 'sk-1', () => Promise.reject('bad address'), set)).rejects.toBe('bad address')
    expect(set).not.toHaveBeenCalled()
    await expect(keepKey(typed, 'sk-1', async () => {}, () => Promise.reject('not saved'))).rejects.toBe('not saved')
  })

  it('never reads the saved choice over the typed fields, and empties the box only once saved', () => {
    const view = readFileSync(new URL('./BrainView.vue', import.meta.url), 'utf8')
    const saveKey = view.match(/const saveKey = [\s\S]*?\n\}\)/)?.[0] ?? ''
    expect(saveKey).toContain('props.brain.state.value = await keepKey(draft.value, key.value, brainProviderKey, brainSet)')
    expect(saveKey).not.toContain('brain.read()')
    expect(saveKey.indexOf("key.value = ''")).toBeGreaterThan(saveKey.indexOf('await keepKey'))
  })
})
