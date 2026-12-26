import { describe, expect, it } from 'vitest'
import { LOOP, SHOT, act, drawing, frame, step } from './layout.js'
import { BOOM, IMG, UNIT } from './effects.js'
const fresh = () => ({ eyes: 0, flare: 0, blade: 0, gleam: 0, shot: 0, hit: 0, burst: -1, foeA: 1, foeB: 1 })
describe('Frontline Unit', () => {
  for (const [w, h, y] of [[1366, 725, 22], [1512, 816, 24], [1920, 1037, 31]]) {
    it(`fills the screen at ${w}x${h} with the head clear of the top row`, () => {
      const f = frame(w, h, { x: 480, y, w: 900 }, IMG, UNIT), tall = (f.scale * IMG.h) / IMG.w
      expect(f.x).toBeLessThanOrEqual(0); expect(f.x + f.scale).toBeGreaterThanOrEqual(w); expect(f.y).toBeLessThanOrEqual(0); expect(f.y + tall).toBeGreaterThanOrEqual(h)
      expect(f.y + UNIT.top * f.scale).toBeGreaterThan(y + 95); expect(f.y + UNIT.hand * f.scale).toBeLessThan(h)
    })
  }
  it('plays every moment in one loop', () => { const seen = new Set(Array.from({ length: LOOP * 4 }, (_, i) => act(i / 4))); expect([...seen].sort()).toEqual(['fly', 'gleam', 'ignite', 'strike']) })
  it('shoots first, then plays all twelve drawings in order, and the enemy comes back later', () => {
    const s = fresh(), seen = []; let before = 0
    for (let i = 0; i < 150; i++) { step(s, 1 / 30, 'strike'); if (s.since < SHOT) { before++; expect(s.burst).toBe(-1) } else if (s.burst >= 0 && s.burst !== seen.at(-1)) seen.push(s.burst) }
    expect(before).toBeGreaterThan(5); expect(seen).toEqual(Array.from({ length: BOOM }, (_, i) => i)); expect(s.foeA).toBe(0)
    for (let i = 0; i < 360; i++) step(s, 1 / 30, 'fly'); expect(s.foeA).toBe(1); expect(s.hit).toBe(0); expect(drawing(99)).toBe(-1)
  })
  it('the eyes burn when a session wakes, then settle', () => {
    const s = fresh(); for (let i = 0; i < 90; i++) step(s, 1 / 30, 'fly', { asleep: true }); expect(s.flare).toBeLessThan(0.05)
    for (let i = 0; i < 20; i++) step(s, 1 / 30, 'fly', { asleep: false }); expect(s.flare).toBeGreaterThan(0.9); for (let i = 0; i < 200; i++) step(s, 1 / 30, 'fly', { asleep: false }); expect(s.flare).toBeLessThan(0.05); expect(s.eyes).toBeGreaterThan(0.95)
  })
})
