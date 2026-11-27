import { describe, expect, it } from 'vitest'
import { formingGlow, orbitPlane, planetAt, planetCircle, starPath, systemScale } from './galaxyLevel.js'

describe('the galaxy level - the pure parts', () => {
  it('moves a star along its own orbit, the same path every time, inside the galaxy', () => {
    const a = starPath(7, 46)
    const b = starPath(7, 46)
    expect(a(3).toArray()).toEqual(b(3).toArray())
    expect(a(0).distanceTo(a(5))).toBeGreaterThan(0.1)
    for (const t of [0, 10, 100]) expect(Math.hypot(a(t).x, a(t).z)).toBeLessThan(46)
  })

  it('brightens a forming cloud with its score, up to the ruler line', () => {
    expect(formingGlow(0)).toBeCloseTo(0.15)
    expect(formingGlow(50)).toBeGreaterThan(formingGlow(10))
    expect(formingGlow(100)).toBeCloseTo(0.75)
    expect(formingGlow(500)).toBeCloseTo(0.75)
  })

  it('circles each planet round its travelling star, inner ones faster, always at its own distance', () => {
    expect(planetCircle(0).speed).toBeGreaterThan(planetCircle(5).speed)
    expect(planetCircle(5).radius).toBeGreaterThan(planetCircle(0).radius)
    const path = starPath(3, 46)
    const plane = orbitPlane(1)
    const orbit = planetCircle(2)
    for (const t of [0, 1.3, 7, 40]) expect(planetAt(path, plane, orbit, t).distanceTo(path(t))).toBeCloseTo(orbit.radius, 5)
    // the circle is tilted well out of the galaxy's plane, so the trail coils
    expect(Math.abs(plane.v.y)).toBeGreaterThan(0.7)
  })

  it('draws every system smaller as its galaxy fills, keeping each coil the same shape', () => {
    expect([systemScale(1), systemScale(6)]).toEqual([1, 1])
    expect(systemScale(24)).toBeCloseTo(0.5)
    expect(systemScale(10_000)).toBe(0.2)
    expect(planetCircle(3, 0.5).radius).toBeCloseTo(planetCircle(3).radius / 2)
    expect(planetCircle(3, 0.5).speed).toBe(planetCircle(3).speed)
  })
})

