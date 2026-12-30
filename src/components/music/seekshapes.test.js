import { describe, expect, it } from 'vitest'
import { builtInThemes } from '../../themes/loader.js'
import { HIGH, MARKS, PAD, SEEK_SHAPES, heightAt, lineOf, partOf, placeOf, seekShape, starsOf, trimOf } from './seekshapes.js'
import { WAVES } from './musicbars.js'

const numbers = (d) => (d.match(/-?\d+(\.\d+)?/g) ?? []).map(Number)

describe("the slider in a theme's shape", () => {
  it('is named by every built-in theme, and each of the four shapes is worn', () => {
    const themes = builtInThemes()
    for (const t of themes) expect(SEEK_SHAPES.slice(1), t.id).toContain(t.musicSeek)
    expect(new Set(themes.map(seekShape)).size).toBe(4)
  })

  it('is the plain line for a theme that names none, or one Castle does not know', () => {
    for (const theme of [null, undefined, {}, { musicSeek: 'dragon' }, { musicSeek: 3 }]) expect(seekShape(theme)).toBe('line')
  })

  it('has a line, a mark and a wave for each shape, inside the picture at both widths of the card', () => {
    for (const shape of SEEK_SHAPES) {
      expect(MARKS[shape]).toMatch(/^M/)
      expect(WAVES[shape]).toBeTruthy()
      for (const width of [140, 370]) {
        const points = numbers(lineOf(shape, width))
        expect(points.every(Number.isFinite)).toBe(true)
        const xs = points.filter((_, i) => i % 2 === 0)
        const ys = points.filter((_, i) => i % 2)
        expect(xs[0]).toBe(PAD)
        expect(xs.at(-1)).toBe(width - PAD)
        expect(Math.min(...ys)).toBeGreaterThan(0)
        expect(Math.max(...ys)).toBeLessThan(HIGH)
        const { fill, stroke } = trimOf(shape, width)
        expect(`${fill}${stroke}`).not.toMatch(/NaN|undefined/)
      }
    }
  })

  it('draws nothing before its width is known', () => {
    for (const shape of SEEK_SHAPES) {
      expect(lineOf(shape, 0)).toBe('')
      expect(trimOf(shape, 0)).toEqual({ fill: '', stroke: '' })
    }
  })

  it('carries the mark on the line, from one end to the other', () => {
    expect(partOf(55, 220)).toBe(0.25)
    expect(partOf(500, 220)).toBe(1)
    expect(partOf(10, 0)).toBe(0)
    expect(placeOf(0, 300)).toBe(PAD)
    expect(placeOf(1, 300)).toBe(300 - PAD)
    for (const s of starsOf(300)) expect(heightAt('stars', s.x, 300)).toBeCloseTo(s.y)
    const stars = starsOf(300)
    const between = heightAt('stars', (stars[0].x + stars[1].x) / 2, 300)
    expect(between).toBeCloseTo((stars[0].y + stars[1].y) / 2)
  })
})
