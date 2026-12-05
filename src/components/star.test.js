import { describe, expect, it, vi } from 'vitest'
import { countries, regionOf, resetEditionStar, sendEditionStar, skyLabel, starArrangement } from './star.js'

describe('a star in the sky', () => {
  it('lists every country by name, and none of the codes that are not one', () => {
    const list = countries('en')
    expect(list.length).toBeGreaterThan(200)
    expect(list.find((c) => c.code === 'MY').name).toBe('Malaysia')
    expect(list.some((c) => ['EU', 'UN', 'ZZ'].includes(c.code))).toBe(false)
  })

  it('pre-fills from the computer\'s own region, any country, or nothing', () => {
    expect(regionOf(['en-MY'])).toBe('MY')
    expect(regionOf(['pt-BR', 'en-US'])).toBe('BR')
    expect(regionOf(['ms_MY.UTF-8'])).toBe('MY')
    expect(regionOf(['en'])).toBe('')
    expect(regionOf([])).toBe('')
  })

  it('sends only labels the sky may show', () => {
    expect(skyLabel('Create', 'x')).toBe('Create')
    expect(skyLabel('<b>Hi</b>', 'x')).toBe('bHi/b')
    expect(skyLabel('visit https://evil.example', 'Work')).toBe('Work')
    expect(skyLabel('', 'Work')).toBe('Work')
    expect(skyLabel('a'.repeat(60), 'x')).toHaveLength(40)
  })

  it('builds the ruler\'s groups with their rooms, hidden ones private', () => {
    const built = starArrangement({})
    expect(built.groups.map((g) => g.key)).toEqual(['companion', 'work', 'create', 'connect', 'system'])
    expect(built.groups[2].rooms.map((r) => r.key)).toContain('photo')
    const mine = starArrangement({ groups: [{ id: 'art', label: 'My Art' }], rooms: { photo: 'art' }, hidden: ['photo'] }, [{ id: 'pack-calendar', label: 'Calendar', group: 'art' }])
    expect(mine.groups).toHaveLength(1)
    expect(mine.groups[0]).toMatchObject({ key: 'art', label: 'My Art', private: false })
    expect(mine.groups[0].rooms.map((r) => [r.key, r.private])).toEqual([['photo', true], ['pack-calendar', false]])
  })

  it('carries only the rooms an edition holds, and no empty group', () => {
    const built = starArrangement({}, [], ['home', 'theme', 'library', 'scriptorium', 'rider-caster'])
    expect(built.groups.map((g) => [g.key, g.rooms.map((r) => r.key)])).toEqual([
      ['companion', ['home']],
      ['work', ['scriptorium']],
      ['create', ['library']],
      ['system', ['theme']],
    ])
  })

  it('sends an edition star once a session, with the region when no country was declared', async () => {
    resetEditionStar()
    const api = {
      techStar: vi.fn(async () => ({ country: '', savedAt: null })),
      techStarCountry: vi.fn(async () => ({})),
      techStarArrangement: vi.fn(async () => ({})),
      getSettings: vi.fn(async () => ({})),
    }
    expect(await sendEditionStar(['home', 'library'], api, ['en-MY'])).toBe(true)
    expect(api.techStarCountry).toHaveBeenCalledWith('MY')
    expect(api.techStarArrangement.mock.calls[0][0].groups.flatMap((g) => g.rooms.map((r) => r.key))).toEqual(['home', 'library'])
    expect(await sendEditionStar(['home', 'library'], api, ['en-MY'])).toBe(false)
    expect(api.techStarArrangement).toHaveBeenCalledTimes(1)
    resetEditionStar()
    expect(await sendEditionStar(null, api)).toBe(false)
  })

  it('keeps a country the member already declared', async () => {
    resetEditionStar()
    const api = { techStar: vi.fn(async () => ({ country: 'JP', savedAt: 'x' })), techStarCountry: vi.fn(), techStarArrangement: vi.fn(async () => ({})), getSettings: vi.fn(async () => null) }
    await sendEditionStar(['home'], api, ['en-MY'])
    expect(api.techStarCountry).not.toHaveBeenCalled()
  })
})
