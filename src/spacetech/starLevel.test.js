import { describe, expect, it } from 'vitest'
import { planetOrbit } from './starLevel.js'

describe('the star level - the pure parts', () => {
  it('puts each group further from the sun and slower than the one before', () => {
    const orbits = [0, 1, 2, 7].map(planetOrbit)
    for (let i = 1; i < orbits.length; i++) {
      expect(orbits[i].radius).toBeGreaterThan(orbits[i - 1].radius)
      expect(orbits[i].speed).toBeLessThan(orbits[i - 1].speed)
    }
  })
})
