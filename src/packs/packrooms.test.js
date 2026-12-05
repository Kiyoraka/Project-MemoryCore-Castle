import { describe, expect, it } from 'vitest'
import { isPackRoom, packIdOf, packTabsOf, packsToFetch } from './packrooms.js'

describe('rooms that came as packs', () => {
  it('makes one tab per installed pack, even one that will not start', () => {
    const list = [
      { id: 'finance', name: 'Finance', room: { key: 'pack-finance', label: 'Finance' }, ok: true },
      { id: 'broken', name: 'broken', room: null, ok: false, problem: 'changed' },
      { name: 'no id' },
      null,
    ]
    expect(packTabsOf(list)).toEqual([
      { id: 'pack-finance', label: 'FINANCE', pack: 'finance' },
      { id: 'pack-broken', label: 'BROKEN', pack: 'broken' },
    ])
    expect(packTabsOf(undefined)).toEqual([])
  })

  it('tells a pack room from a built-in one', () => {
    expect([isPackRoom('pack-finance'), isPackRoom('finance'), isPackRoom('pack-'), isPackRoom(null)]).toEqual([true, false, false, false])
    expect([packIdOf('pack-finance'), packIdOf('library')]).toEqual(['finance', ''])
  })
})

describe('the packs an edition fetches at sign-in', () => {
  const shelf = [
    { id: 'rider-caster', version: '1.0.0', state: 'owned', installed: null },
    { id: 'finance', version: '2.0.0', state: 'free', installed: '2.0.0' },
    { id: 'calendar', version: '1.1.0', state: 'free', installed: '1.0.0' },
    { id: 'stars', version: '1.0.0', state: 'available', installed: null },
    { id: 'locked-one', version: '1.0.0', state: 'locked', installed: null },
  ]
  it('fetches what the account holds, owned or free, missing or older here', () => {
    expect(packsToFetch(shelf, ['theme', 'rider-caster', 'finance', 'calendar', 'stars', 'locked-one'])).toEqual(['rider-caster', 'calendar'])
  })
  it('never fetches what the account does not hold', () => {
    expect(packsToFetch(shelf, ['theme'])).toEqual([])
    expect(packsToFetch(shelf, null)).toEqual([])
  })
})
