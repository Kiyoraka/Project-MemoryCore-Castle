import { describe, expect, it } from 'vitest'
import { formingGlow, starPath } from './galaxyLevel.js'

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
})
