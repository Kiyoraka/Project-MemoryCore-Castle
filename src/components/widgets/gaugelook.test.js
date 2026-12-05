import { describe, expect, it } from 'vitest'
import { REDLINE, arcPath, gaugeLook, lookOf, needleAngle, pointAt, scaleMarks, setGaugeLook, ticks } from './gaugelook.js'

describe('the look of HOME meters', () => {
  it('takes the look a theme asks for, or the ring', () => {
    expect(lookOf({ gaugeLook: 'speedometer' })).toBe('speedometer')
    expect(lookOf({ gaugeLook: 'energy' })).toBe('energy')
    expect(lookOf({ gaugeLook: 'digital' })).toBe('digital')
    expect(lookOf({ gaugeLook: 'neon' })).toBe('ring')
    expect(lookOf(null)).toBe('ring')
    setGaugeLook({ gaugeLook: 'speedometer' })
    expect(gaugeLook.value).toBe('speedometer')
    setGaugeLook({})
    expect(gaugeLook.value).toBe('ring')
  })

  it('swings the needle from 8 o\'clock to 4 o\'clock, never past either end', () => {
    expect(needleAngle(0)).toBe(-120)
    expect(needleAngle(50)).toBe(0)
    expect(needleAngle(100)).toBe(120)
    expect(needleAngle(140)).toBe(120)
    expect(needleAngle(-5)).toBe(-120)
    expect(needleAngle('x')).toBe(-120)
  })

  it('places points clockwise from straight up', () => {
    expect(pointAt(40, 40, 30, 0)).toEqual({ x: 40, y: 10 })
    expect(pointAt(40, 40, 30, 90)).toEqual({ x: 70, y: 40 })
  })

  it('draws the arc and the redline, and the ticks with every fifth one long', () => {
    expect(arcPath(40, 40, 30, 0, 100)).toMatch(/^M [\d.]+ [\d.]+ A 30 30 0 1 1 [\d.]+ [\d.]+$/)
    expect(arcPath(40, 40, 30, REDLINE, 100)).toContain(' 0 0 1 ')
    const t = ticks(40, 40, 30, 10)
    expect(t).toHaveLength(11)
    expect(t.filter((x) => x.major)).toHaveLength(3)
  })

  it('gives each big dial its own scale: a speedometer, a tachometer and a fuel gauge', () => {
    expect(scaleMarks('cpu', 100, 100, 60).map((m) => m.text)).toEqual(['0', '20', '40', '60', '80', '100'])
    expect(scaleMarks('memory', 100, 100, 60).map((m) => m.text)).toEqual(['0', '2', '4', '6', '8', '10'])
    expect(scaleMarks('digital', 100, 100, 60).map((m) => m.text)).toEqual(['0', '25', '50', '75', '100'])
    const fuel = scaleMarks('disk', 100, 100, 60)
    expect(fuel.map((m) => m.text)).toEqual(['E', '½', 'F'])
    expect(fuel[1]).toMatchObject({ x: 100, y: 40 })
    expect(fuel[0].x).toBeLessThan(100)
    expect(fuel[2].x).toBeGreaterThan(100)
  })
})
