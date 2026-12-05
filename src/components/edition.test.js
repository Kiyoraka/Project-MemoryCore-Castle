import { describe, expect, it, vi } from 'vitest'

vi.mock('../api/castle.js', () => ({ editionInfo: vi.fn(async () => ({ slug: 'izwan', name: 'MemoryCore Castle Izwan', public: false, gate: true, colours: '#1d2433,#c9a24b' })) }))

import { PUBLIC_EDITION, canResearch, edition, editionColours, hasFeature, loadEdition, titleSuffix } from './edition.js'

describe('the edition', () => {
  it('is the public Castle until the core answers, then the build it is', async () => {
    expect(edition.value).toEqual(PUBLIC_EDITION)
    await loadEdition()
    expect(edition.value.name).toBe('MemoryCore Castle Izwan')
    expect(edition.value.gate).toBe(true)
  })

  it('names itself after MEMORYCORE only when it is an edition', () => {
    expect(titleSuffix(PUBLIC_EDITION)).toBe('')
    expect(titleSuffix({ public: false, name: 'MemoryCore Castle Izwan' })).toBe('IZWAN')
    expect(titleSuffix({ public: false, name: 'Cassia Desk' })).toBe('CASSIA DESK')
  })

  it('holds a feature only as an edition whose account lists it', () => {
    expect(hasFeature({ gate: true, rooms: ['library', 'rider-caster'] }, 'rider-caster')).toBe(true)
    expect(hasFeature({ gate: true, rooms: ['library'] }, 'rider-caster')).toBe(false)
    expect(hasFeature({ gate: true, rooms: null }, 'research')).toBe(false)
    // the public Castle never holds an edition's feature, whatever list it read
    expect(hasFeature({ gate: false, rooms: ['research'] }, 'research')).toBe(false)
    expect(hasFeature(null, 'research')).toBe(false)
  })

  it('researches always in the public Castle, and in an edition only with research', () => {
    expect(canResearch({ gate: false, rooms: null })).toBe(true)
    expect(canResearch(undefined)).toBe(true)
    expect(canResearch({ gate: true, rooms: ['theme', 'library', 'scriptorium'] })).toBe(false)
    expect(canResearch({ gate: true, rooms: ['library', 'research'] })).toBe(true)
  })

  it('reads its colours, or none', () => {
    expect(editionColours({ colours: '#1d2433,#c9a24b' })).toEqual({ ground: '#1d2433', accent: '#c9a24b' })
    expect(editionColours({ colours: '#123' })).toEqual({ ground: '#123', accent: null })
    expect(editionColours({ colours: 'red' })).toBeNull()
    expect(editionColours(PUBLIC_EDITION)).toBeNull()
  })
})
