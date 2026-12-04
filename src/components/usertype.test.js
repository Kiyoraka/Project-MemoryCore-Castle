import { describe, expect, it, vi } from 'vitest'

vi.mock('../api/castle.js', () => ({ getSettings: vi.fn(), memberStatus: vi.fn(), editionInfo: vi.fn() }))

import { cleanName, readable, titleWord, userTypeOf } from './usertype.js'
import { PUBLIC_EDITION } from './edition.js'

const card = (more = {}) => ({ signedIn: true, card: 'active', foundation: 'NONE', ruler: { is: false }, ...more })

describe('who you are in the top bar', () => {
  it('names each member by what the Portfolio says', () => {
    expect(userTypeOf(null)).toBe('TRAVELLER')
    expect(userTypeOf({ signedIn: false, card: 'unknown' })).toBe('TRAVELLER')
    expect(userTypeOf(card({ expired: true }))).toBe('TRAVELLER')
    expect(userTypeOf(card({ card: 'inactive' }))).toBe('TRAVELLER')
    expect(userTypeOf(card())).toBe('CIVILIAN')
    expect(userTypeOf(card({ foundation: 'PENDING' }))).toBe('CIVILIAN')
    expect(userTypeOf(card({ foundation: 'APPROVED' }))).toBe('LORD')
    expect(userTypeOf(card({ foundation: 'APPROVED', ruler: { is: true } }))).toBe('RULER')
    expect(userTypeOf(card({ ruler: { is: true } }))).toBe('RULER')
    // the Portfolio's own userType wins when it sends one (E.154)
    expect(userTypeOf(card({ userType: 'lord' }))).toBe('LORD')
    expect(userTypeOf(card({ userType: 'traveller' }))).toBe('CIVILIAN', 'a signed-in card is never a Traveller')
    expect(userTypeOf({ signedIn: false, userType: 'ruler' })).toBe('TRAVELLER')
  })

  it('keeps the last type when the Portfolio could not be reached', () => {
    expect(readable({ signedIn: true, card: 'unknown', problem: 'The Portfolio could not be reached.' })).toBe(false)
    expect(readable({ signedIn: false, card: 'unknown' })).toBe(true)
    expect(readable(card({ card: 'inactive' }))).toBe(true)
    expect(readable(card())).toBe(true)
  })

  it('says the edition first, a ruler\'s own name next, then the rank', () => {
    const izwan = { public: false, name: 'MemoryCore Castle Izwan' }
    expect(titleWord({ edition: izwan, userType: 'RULER', castleName: 'Ashran' })).toBe('IZWAN')
    expect(titleWord({ edition: PUBLIC_EDITION, userType: 'RULER', castleName: 'Ashran' })).toBe('ASHRAN')
    expect(titleWord({ edition: PUBLIC_EDITION, userType: 'RULER', castleName: '' })).toBe('RULER')
    expect(titleWord({ edition: PUBLIC_EDITION, userType: 'LORD', castleName: 'Ashran' })).toBe('LORD', 'only a ruler names their Castle')
    expect(titleWord({ edition: PUBLIC_EDITION, userType: 'odd' })).toBe('TRAVELLER')
  })

  it('keeps a ruler\'s name to plain words of at most 20', () => {
    expect(cleanName('  Castle   Izwan!! ')).toBe('CASTLE IZWAN')
    expect(cleanName('<b>x</b>')).toBe('BXB')
    expect(cleanName('a'.repeat(30))).toHaveLength(20)
    expect(cleanName(null)).toBe('')
  })
})
