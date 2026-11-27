import { describe, expect, it } from 'vitest'
import { GALAXY_TONES, galaxyPlaces, galaxyRadius } from './scene.js'

describe('the sky - the pure parts', () => {
  it('puts the first galaxy in the middle and the rest on a ring, the same every time', () => {
    const places = galaxyPlaces(5)
    expect(places[0]).toMatchObject({ x: 0, y: 0, z: 0 })
    for (const p of places.slice(1)) expect(Math.hypot(p.x, p.z / 0.7)).toBeGreaterThan(60)
    expect(galaxyPlaces(5)).toEqual(places)
    expect(galaxyPlaces(0)).toEqual([])
  })

  it('grows a galaxy with its rulers, within bounds', () => {
    expect(galaxyRadius(0)).toBe(12)
    expect(galaxyRadius(4)).toBeGreaterThan(galaxyRadius(1))
    expect(galaxyRadius(10_000)).toBe(26)
    expect(GALAXY_TONES.every((t) => t.length === 3)).toBe(true)
  })
})
