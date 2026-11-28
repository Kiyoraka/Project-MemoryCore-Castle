import { describe, expect, it } from 'vitest'
import { moonOrbit, planetOrbit } from './starLevel.js'

describe('the star level - the pure parts', () => {
  it('puts each planet further out and slower than the one before', () => {
    const orbits = [0, 1, 2, 6].map(planetOrbit)
    for (let i = 1; i < orbits.length; i++) {
      expect(orbits[i].radius).toBeGreaterThan(orbits[i - 1].radius)
      expect(orbits[i].speed).toBeLessThan(orbits[i - 1].speed)
    }
  })

  it('rings the moons further out one by one, wider when their planet is chosen', () => {
    expect(moonOrbit(1, 1, 0).radius).toBeGreaterThan(moonOrbit(0, 1, 0).radius)
    expect(moonOrbit(2, 1, 1).radius).toBeGreaterThan(moonOrbit(2, 1, 0).radius)
    expect(moonOrbit(0, 1, 0).speed).toBeGreaterThan(moonOrbit(4, 1, 0).speed)
    expect(moonOrbit(50, 1, 0).speed).toBeGreaterThan(0)
  })
})
