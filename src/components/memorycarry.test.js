import { describe, expect, it } from 'vitest'
import { carried, dreamLine, suggestedCap, tokenWords } from './memorycarry.js'

describe('what the companion carries', () => {
  it('says a weight as an estimate', () => {
    expect(tokenWords(1234)).toBe('about 1,234 tokens')
  })

  it('splits the files from the session and counts only what wakes', () => {
    const c = carried([
      { kind: 'file', name: 'master-memory.md', tokens: 100, wakes: true },
      { kind: 'file', name: 'notes.md', tokens: 50, wakes: false },
      { kind: 'section', name: 'Open threads', tokens: 30, wakes: true },
    ])
    expect([c.files.length, c.sections.length, c.waking]).toEqual([2, 1, 130])
  })

  it('suggests a cap with room to breathe, as Castle does', () => {
    expect([suggestedCap(0), suggestedCap(400), suggestedCap(1000)]).toEqual([200, 500, 1300])
  })

  it('says where a dream change stands and its proof', () => {
    expect(dreamLine({ state: 'proposed', proof: 'diary:2026-11-30' })).toBe('waiting for you · proof: diary 2026-11-30')
    expect(dreamLine({ state: 'accepted', proof: 'x' })).toBe('accepted')
  })

  it('leaves a sleeping section out of what wakes', () => {
    const c = carried([{ kind: 'section', name: 'Backlog', tokens: 400, wakes: false, sleeps: true }, { kind: 'section', name: 'Today', tokens: 10, wakes: true }])
    expect(c.waking).toBe(10)
  })
})
