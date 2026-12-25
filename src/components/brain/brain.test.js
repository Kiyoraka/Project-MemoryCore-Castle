import { describe, expect, it } from 'vitest'
import { entriesOf, logWords, meterOf, recently, recentLines, roadWords } from './brain.js'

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
