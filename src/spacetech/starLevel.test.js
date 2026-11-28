import { describe, expect, it } from 'vitest'
import { planetOrbit } from './starLevel.js'
import { asteroidPlace, moonOrbit, roomOrbit } from './groupLevel.js'

describe('the star and group levels - the pure parts', () => {
  it('puts each group further from the sun and slower than the one before', () => {
    const orbits = [0, 1, 2, 7].map(planetOrbit)
    for (let i = 1; i < orbits.length; i++) {
      expect(orbits[i].radius).toBeGreaterThan(orbits[i - 1].radius)
      expect(orbits[i].speed).toBeLessThan(orbits[i - 1].speed)
    }
  })

  it('puts each room further from its group and slower than the one before', () => {
    const orbits = [0, 1, 5, 11].map(roomOrbit)
    for (let i = 1; i < orbits.length; i++) {
      expect(orbits[i].radius).toBeGreaterThan(orbits[i - 1].radius)
      expect(orbits[i].speed).toBeLessThan(orbits[i - 1].speed)
    }
  })

  it('rings moons further out one by one and spreads them, and asteroids, when their room is chosen', () => {
    expect(moonOrbit(1, 1, 0).radius).toBeGreaterThan(moonOrbit(0, 1, 0).radius)
    expect(moonOrbit(2, 1, 1).radius).toBeGreaterThan(moonOrbit(2, 1, 0).radius)
    expect(moonOrbit(50, 1, 0).speed).toBeGreaterThan(0)
    const tidy = asteroidPlace(2, 6, 1, 0, 3)
    expect(asteroidPlace(2, 6, 1, 0, 3)).toEqual(tidy) // the same place every time
    const spread = asteroidPlace(2, 6, 1, 1, 3)
    expect(Math.hypot(spread.x, spread.z)).toBeGreaterThan(Math.hypot(tidy.x, tidy.z))
  })
})
