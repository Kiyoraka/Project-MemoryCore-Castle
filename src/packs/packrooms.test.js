import { describe, expect, it } from 'vitest'
import { isPackRoom, packIdOf, packTabsOf } from './packrooms.js'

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
