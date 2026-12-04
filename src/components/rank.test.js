import { describe, expect, it, vi } from 'vitest'

vi.mock('../api/castle.js', () => ({ getSettings: vi.fn(), memberStatus: vi.fn(), editionInfo: vi.fn() }))

import { cleanName, rankOf, readable, titleWord } from './rank.js'
import { PUBLIC_EDITION } from './edition.js'

const card = (more = {}) => ({ signedIn: true, card: 'active', foundation: 'NONE', ruler: { is: false }, ...more })

describe('the rank in the top bar', () => {
  it('names each member by what the Portfolio says', () => {
    expect(rankOf(null)).toBe('TRAVELLER')
    expect(rankOf({ signedIn: false, card: 'unknown' })).toBe('TRAVELLER')
    expect(rankOf(card({ expired: true }))).toBe('TRAVELLER')
    expect(rankOf(card({ card: 'inactive' }))).toBe('TRAVELLER')
    expect(rankOf(card())).toBe('CIVILIAN')
    expect(rankOf(card({ foundation: 'PENDING' }))).toBe('CIVILIAN')
    expect(rankOf(card({ foundation: 'APPROVED' }))).toBe('LORD')
    expect(rankOf(card({ foundation: 'APPROVED', ruler: { is: true } }))).toBe('RULER')
    expect(rankOf(card({ ruler: { is: true } }))).toBe('RULER')
  })

  it('keeps the last rank when the Portfolio could not be reached', () => {
    expect(readable({ signedIn: true, card: 'unknown', problem: 'The Portfolio could not be reached.' })).toBe(false)
    expect(readable({ signedIn: false, card: 'unknown' })).toBe(true)
    expect(readable(card({ card: 'inactive' }))).toBe(true)
    expect(readable(card())).toBe(true)
  })

  it('says the edition first, a ruler\'s own name next, then the rank', () => {
    const izwan = { public: false, name: 'MemoryCore Castle Izwan' }
    expect(titleWord({ edition: izwan, rank: 'RULER', castleName: 'Ashran' })).toBe('IZWAN')
    expect(titleWord({ edition: PUBLIC_EDITION, rank: 'RULER', castleName: 'Ashran' })).toBe('ASHRAN')
    expect(titleWord({ edition: PUBLIC_EDITION, rank: 'RULER', castleName: '' })).toBe('RULER')
    expect(titleWord({ edition: PUBLIC_EDITION, rank: 'LORD', castleName: 'Ashran' })).toBe('LORD', 'only a ruler names their Castle')
    expect(titleWord({ edition: PUBLIC_EDITION, rank: 'odd' })).toBe('TRAVELLER')
  })

  it('keeps a ruler\'s name to plain words of at most 20', () => {
    expect(cleanName('  Castle   Izwan!! ')).toBe('CASTLE IZWAN')
    expect(cleanName('<b>x</b>')).toBe('BXB')
    expect(cleanName('a'.repeat(30))).toHaveLength(20)
    expect(cleanName(null)).toBe('')
  })
})
