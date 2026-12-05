import { describe, expect, it } from 'vitest'
import { badgeWords, keepBadges, keptBadges, orbPicture, orbStyle, orbsOf } from './homeorbs.js'

const sealed = { id: 'rider-caster', ok: true, sealed: true, home: { orbs: [{ id: 'rider', label: 'RIDER' }, { id: 'caster', label: 'CASTER' }] } }

describe('HOME orbs from a sealed pack', () => {
  it('come only from a pack that starts and carries his seal', () => {
    expect(orbsOf([sealed]).map((o) => o.key)).toEqual(['rider-caster.rider', 'rider-caster.caster'])
    expect(orbsOf([{ ...sealed, sealed: false }])).toEqual([])
    expect(orbsOf([{ ...sealed, ok: false }])).toEqual([])
    expect(orbsOf([{ ...sealed, home: { orbs: [{ id: '', label: 'X' }, { id: 'y', label: ' ' }] } }])).toEqual([])
    expect(orbsOf(null)).toEqual([])
  })

  it('wear the theme: its picture for each orb and its ring and glow', () => {
    const theme = { orbs: { ring: '#c9a24b', glow: '#ffcf7a', images: { 'rider-caster.rider': '/u/rider.png' } } }
    expect(orbPicture(theme, 'rider-caster.rider')).toBe('/u/rider.png')
    expect(orbPicture(theme, 'rider-caster.caster')).toBeNull()
    expect(orbStyle(theme)).toEqual({ '--orb-ring': '#c9a24b', '--orb-glow': '#ffcf7a' })
    expect(orbStyle(null)).toEqual({})
    expect(orbStyle({ orbs: { size: 176 } })).toEqual({ '--orb-size': '176px' })
  })

  it('say how many new things wait, and keep it for the next visit', () => {
    expect(badgeWords(0)).toBe('')
    expect(badgeWords(7)).toBe('7')
    expect(badgeWords(150)).toBe('99+')
    const store = new Map()
    const storage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) }
    keepBadges({ 'rider-caster.rider': 3 }, storage)
    expect(keptBadges(storage)).toEqual({ 'rider-caster.rider': 3 })
    expect(keptBadges({ getItem: () => 'not json' })).toEqual({})
  })
})
