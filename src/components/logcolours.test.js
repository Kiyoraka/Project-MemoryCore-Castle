import { describe, expect, it } from 'vitest'
import { brightness, logColours } from './logcolours.js'

describe('the colours of the Log', () => {
  it('reads a colour as themes write it', () => {
    expect(brightness('#ffffff')).toBe(1)
    expect(brightness(' #000 ')).toBe(0)
    expect(brightness('rgb(19, 26, 43)')).toBeCloseTo(brightness('#131a2b'))
    expect(brightness('rgba(255 255 255 / 0.5)')).toBe(1)
    expect(brightness('color-mix(in srgb, red, blue)')).toBeNull()
    expect(brightness('')).toBeNull()
  })
  it('leaves the colours alone on a dark panel, and when it cannot tell', () => {
    for (const text of ['#eef7fb', 'color-mix(in srgb, red, blue)', '']) expect(logColours({ text, accent: '#35cbea' })).toMatchObject({ minimumContrastRatio: 1, theme: { background: 'rgba(0, 0, 0, 0)', foreground: text } })
  })
  it('keeps words readable on a light panel', () => {
    expect(logColours({ text: '#131a2b', accent: '#0a6fb5' })).toMatchObject({ minimumContrastRatio: 4.5, theme: { background: 'rgba(255, 255, 255, 0)', foreground: '#131a2b', cursor: '#0a6fb5' } })
  })
})
