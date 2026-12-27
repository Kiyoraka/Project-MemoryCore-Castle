import { describe, expect, it } from 'vitest'
import { carried, dreamLine, inOrder, noteChoice, noRoom, suggestedCap, tokenWords, wakeNotesNumber } from './memorycarry.js'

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

describe('the lighter wake', () => {
  it('reads each note as one of three choices', () => {
    expect(noteChoice({ sleeps: false, always: false })).toBe('auto')
    expect(noteChoice({ sleeps: false, always: true })).toBe('always')
    expect(noteChoice({ sleeps: true, always: false })).toBe('sleep')
  })

  it('says there was no room only of an automatic note that does not wake', () => {
    expect(noRoom({ wakes: false, sleeps: false, always: false })).toBe(true)
    expect(noRoom({ wakes: true, sleeps: false, always: false })).toBe(false)
    expect(noRoom({ wakes: false, sleeps: true, always: false })).toBe(false)
  })

  it('takes a whole number from 1,000 to 100,000, commas and all', () => {
    expect(wakeNotesNumber('8,000')).toBe(8000)
    expect(wakeNotesNumber(' 1000 ')).toBe(1000)
    expect(wakeNotesNumber('100000')).toBe(100000)
    for (const bad of ['999', '100001', '0', '', 'many', '1500.5', '-8000', '1e4']) expect(wakeNotesNumber(bad), bad).toBeNull()
  })

  it('runs one job after another, so an older answer never lands last', async () => {
    const queue = inOrder()
    const seen = []
    const slow = queue(() => new Promise((done) => setTimeout(() => done(seen.push('first')), 10)))
    const bad = queue(async () => { throw new Error('refused') })
    const fast = queue(async () => seen.push('second'))
    await expect(bad).rejects.toThrow('refused')
    await Promise.all([slow, fast])
    expect(seen).toEqual(['first', 'second'])
  })
})
