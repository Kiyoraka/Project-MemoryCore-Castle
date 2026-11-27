import { describe, expect, it } from 'vitest'
import { beltPlace, planetOrbit } from './starLevel.js'

describe('the star level - the pure parts', () => {
  it('puts each planet further out and slower than the one before', () => {
    const orbits = [0, 1, 2, 6].map(planetOrbit)
    for (let i = 1; i < orbits.length; i++) {
      expect(orbits[i].radius).toBeGreaterThan(orbits[i - 1].radius)
      expect(orbits[i].speed).toBeLessThan(orbits[i - 1].speed)
    }
  })

  it('rings the books around their planet, the same place every time, wider when spread', () => {
    const tidy = beltPlace(3, 15, 3, 0.9, 2)
    expect(beltPlace(3, 15, 3, 0.9, 2)).toEqual(tidy)
    const r = Math.hypot(tidy.x, tidy.z)
    expect(r).toBeGreaterThanOrEqual(3)
    expect(r).toBeLessThanOrEqual(3.9)
    const spread = beltPlace(3, 15, 6, 3.1, 2)
    expect(Math.hypot(spread.x, spread.z)).toBeGreaterThan(r)
    // the rocks go all the way round
    const angles = Array.from({ length: 15 }, (_, i) => beltPlace(i, 15, 3, 0.9, 2).angle)
    expect(Math.max(...angles) - Math.min(...angles)).toBeGreaterThan(Math.PI)
  })
})
