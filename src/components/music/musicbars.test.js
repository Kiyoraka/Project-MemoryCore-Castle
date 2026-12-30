import { describe, expect, it } from 'vitest'
import { PAST, RING_BARS, acrossOf, atRest, lively, loudOf, pastOf, ringOf, smooth, swellOf, waveCount, waveOf } from './musicbars.js'

const loud = new Float32Array(32).fill(1)
const quiet = new Float32Array(32)

describe("the card's dancing sound", () => {
  it('rises at once and sinks slowly to a full rest', () => {
    let values = smooth(quiet, loud, 32)
    expect(values[0]).toBeGreaterThan(0.5)
    expect(atRest(values)).toBe(false)
    const after = smooth(values, quiet, 32)
    expect(values[0] - after[0]).toBeLessThan(0.2)
    for (let i = 0; i < 60; i++) values = smooth(values, quiet, 32)
    expect(atRest(values)).toBe(true)
  })

  it('lets a weak high note dance as far as a strong low one, and leaves near silence small', () => {
    let peaks = null
    for (const low of [0.9, 0.6]) peaks = lively([low, low / 3, 0.01], peaks).peaks
    const { values } = lively([0.9, 0.3, 0.01], peaks)
    expect(values[0]).toBeGreaterThan(0.95)
    expect(values[1]).toBeGreaterThan(0.95)
    expect(values[2]).toBeLessThan(0.01)
    // the peaks sink, so a quiet song after a loud one dances too
    for (let i = 0; i < 400; i++) peaks = lively([0.3, 0.3, 0], peaks).peaks
    expect(lively([0.3, 0.3, 0], peaks).values[0]).toBeGreaterThan(0.95)
  })

  it('dances across the whole width, the same on both sides, also without high notes', () => {
    const none = new Float32Array(PAST)
    const across = acrossOf(Float32Array.from({ length: 32 }, (_, i) => 1 - i / 31), none, 61)
    expect(across).toHaveLength(61)
    expect(across[30]).toBeCloseTo(1)
    expect(across[0]).toBeCloseTo(across[60])
    expect(acrossOf(quiet, none, 0)).toHaveLength(0)
    // a beat runs from the middle to both ends, and then it is over
    let past = none
    for (let i = 0; i < PAST; i++) past = pastOf(past, 0.8)
    expect(Math.min(...acrossOf(quiet, past, 61))).toBeGreaterThan(0.3)
    for (let i = 0; i < PAST; i++) past = pastOf(past, 0)
    expect(atRest(past)).toBe(true)
  })

  it('knows how loud a song is by the bands that sound', () => {
    expect(loudOf(quiet)).toBe(0)
    expect(loudOf(Float32Array.from([0.5, 0.7, 0, 0]))).toBeCloseTo(0.6)
  })

  it('spreads its bars evenly over the width', () => {
    const bars = waveOf(new Float32Array(waveCount(370)), 370, 24)
    expect(bars[0].x).toBeGreaterThan(0)
    expect(370 - bars.at(-1).x).toBeCloseTo(bars[0].x)
  })

  it('keeps every bar inside the card', () => {
    for (const bar of ringOf(loud, 35, 11)) expect(bar.to).toBeLessThanOrEqual(46)
    expect(ringOf(quiet, 35, 11)).toHaveLength(RING_BARS)
    for (const { half } of waveOf(acrossOf(loud, new Float32Array(PAST).fill(1), waveCount(300)), 300, 24)) expect(half).toBeLessThanOrEqual(12)
    for (const [, y] of swellOf(loud, 300, 24, 1.3)) {
      expect(y).toBeGreaterThan(0)
      expect(y).toBeLessThan(24)
    }
  })
})
