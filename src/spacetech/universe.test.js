import { describe, expect, it } from 'vitest'
import sample from './sample-universe.json'
import { QUALITIES, glowOf, orbitOrder, qualityFor, readUniverse, rulerWeight, rulersIn, searchUniverse, sunGrowth, sunSpeed, weightOf } from './universe.js'

describe('the universe', () => {
  it('reads galaxies, rulers, planets and their technologies, and leaves everything else', () => {
    const u = readUniverse({
      sample: true,
      extra: 'ignored',
      galaxies: [
        { key: 'MY', label: 'Malaysia', rulers: [{ id: 'k', name: 'Kiyoraka', score: 100, planets: [{ key: 'companion', label: 'Companion', books: [{ ref: 'w/a', title: 'A' }], technologies: [{ id: 'rider', title: 'Rider' }, { title: 'no id' }] }] }] },
        { key: 'MY', rulers: [{ id: 'f', name: 'New', forming: true }] },
        { label: 'Somewhere', rulers: [{ id: 'w', state: 'dwarf', planets: [{ key: 'p', private: true, label: 'Secret', technologies: [{ id: 's' }] }] }] },
        { key: 'XX', rulers: [{ name: 'no id' }] },
      ],
    })
    expect(u.sample).toBe(true)
    expect(u.galaxies.map((g) => [g.key, g.label, g.rulers.length])).toEqual([
      ['MY', 'Malaysia', 2],
      ['', 'Wanderers', 1],
    ])
    const kiyo = u.galaxies[0].rulers[0]
    expect(kiyo.planets[0].technologies).toEqual([{ id: 'rider', title: 'Rider' }])
    expect(kiyo.planets[0].books).toBeUndefined() // books are not in the sky (settled Nov 28)
    expect(rulersIn(u.galaxies[0])).toBe(1)
    const dwarf = u.galaxies[1].rulers[0]
    expect([dwarf.state, dwarf.name]).toEqual(['dwarf', 'A ruler'])
    expect(dwarf.planets[0]).toMatchObject({ private: true, label: '', technologies: [] })
    expect(readUniverse(null)).toEqual({ sample: false, galaxies: [] })
  })

  it('glows by what a planet holds, a private one barely', () => {
    expect(glowOf({ technologies: [] })).toBe(0.25)
    expect(glowOf({ technologies: new Array(5).fill({}) })).toBeGreaterThan(glowOf({ technologies: [{}] }))
    expect(glowOf({ technologies: new Array(500).fill({}) })).toBe(1)
    expect(glowOf({ private: true })).toBe(0.12)
  })

  it('keeps the sample sky in the shape the reader expects: technology only', () => {
    const u = readUniverse(sample)
    expect(u.sample).toBe(true)
    expect(u.galaxies.map((g) => g.label)).toEqual(['Malaysia', 'Indonesia', 'Japan', 'Singapore', 'Wanderers'])
    const kiyo = u.galaxies[0].rulers.find((r) => r.id === 'kiyoraka')
    expect(kiyo.planets.map((p) => p.key)).toEqual(['studio', 'worlds', 'companion', 'daily', 'writing'])
    expect(rulerWeight(kiyo)).toBe(10)
    const everyone = u.galaxies.flatMap((g) => g.rulers)
    expect(everyone.some((r) => r.state === 'dwarf')).toBe(true)
    expect(everyone.some((r) => r.forming)).toBe(true)
    expect(everyone.some((r) => r.planets.some((p) => p.private))).toBe(true)
    // nobody real but him is named in the sample
    expect(everyone.filter((r) => r.id !== 'kiyoraka').every((r) => /^Sample /.test(r.name))).toBe(true)
  })

  it('starts a modest computer low, a strong one high, reduced motion still', () => {
    expect(qualityFor({ cores: 4, gpu: 'ANGLE (NVIDIA GeForce RTX 3060)' })).toBe('low')
    expect(qualityFor({ cores: 8, memory: 4, gpu: 'NVIDIA' })).toBe('low')
    expect(qualityFor({ cores: 12, gpu: 'ANGLE (Intel(R) UHD Graphics 620)' })).toBe('low')
    expect(qualityFor({ cores: 16, gpu: 'ANGLE (NVIDIA GeForce RTX 4070)' })).toBe('high')
    expect(qualityFor({ cores: 8, gpu: 'ANGLE (AMD Radeon RX 6600)' })).toBe('high')
    expect(qualityFor({ cores: 8, gpu: 'something new' })).toBe('medium')
    expect(qualityFor({ cores: 16, gpu: 'Google SwiftShader' })).toBe('still')
    expect(qualityFor({ cores: 16, gpu: 'NVIDIA', reducedMotion: true })).toBe('still')
    expect(Object.keys(QUALITIES)).toEqual(['still', 'low', 'medium', 'high'])
    expect(QUALITIES.low.trails).toBe(false)
  })

  it('puts the fullest planet on the innermost orbit', () => {
    const p = (key, techs, priv = false) => ({ key, private: priv, technologies: new Array(techs).fill({}) })
    const planets = [p('writing', 1), p('studio', 3), p('secret', 9, true), p('worlds', 2), p('daily', 2)]
    expect(orbitOrder(planets).map((x) => x.key)).toEqual(['studio', 'worlds', 'daily', 'writing', 'secret'])
    expect(planets[0].key).toBe('writing') // the ruler's own list is untouched
    expect([weightOf(p('a', 3)), weightOf(p('b', 9, true)), weightOf(null)]).toEqual([3, 0, 0])
    expect(orbitOrder(readUniverse(sample).galaxies[0].rulers[0].planets)[0].key).toBe('studio')
  })

  it('grows a sun with all its ruler holds - its size capped, its speed never', () => {
    const ruler = { planets: [{ technologies: [{}, {}] }, { private: true, technologies: [{}] }, { technologies: [{}] }] }
    expect(rulerWeight(ruler)).toBe(3)
    expect(sunGrowth(0)).toBe(1)
    expect(sunGrowth(49)).toBeGreaterThan(1.2)
    expect(sunGrowth(1e9)).toBe(1.5)
    expect(sunSpeed(10)).toBe(1)
    expect(sunSpeed(100)).toBeCloseTo(2)
    expect(sunSpeed(1000)).toBeCloseTo(3)
    expect(sunSpeed(10000)).toBeCloseTo(4)
    expect(sunSpeed(1e9)).toBeGreaterThan(sunSpeed(1e8)) // never capped
    expect(sunSpeed(0)).toBe(0.5)
  })

  it('searches the technologies of the universe, lights what holds them, never a private planet', () => {
    const u = readUniverse(sample)
    const r = searchUniverse(u, 'paint')
    expect(r.matches).toHaveLength(1)
    expect(r.matches[0]).toMatchObject({ kind: 'tech', item: { title: 'Paint' } })
    expect(r.lit.has('galaxy:MY')).toBe(true)
    expect(r.lit.has('ruler:kiyoraka')).toBe(true)
    expect(r.lit.has('galaxy:JP')).toBe(false)
    expect(searchUniverse(u, 'companion').matches.map((m) => m.item.title)).toEqual(['Rider', 'Caster'])
    // the sample's private planet holds 'Sample technology', but a search never reaches it
    expect(searchUniverse(u, 'sample technology').matches.every((m) => !m.planet.private)).toBe(true)
    expect(searchUniverse(u, '   ')).toEqual({ lit: null, matches: [] })
    expect(searchUniverse(u, 'sample', 3).matches.length).toBe(3)
  })
})
