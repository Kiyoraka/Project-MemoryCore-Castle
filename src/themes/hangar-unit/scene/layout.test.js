import { describe, expect, it } from 'vitest'
import { IMG, UNIT } from './effects.js'
import { LOOP, act, frame, step } from './layout.js'

describe('Hangar Unit: where the machine stands', () => {
  for (const [w, h, x, gw] of [[1366, 718, 460, 880], [1512, 811, 508, 974], [1920, 1032, 634, 1246], [1512, 811, 92, 1390]]) {
    it(`covers the screen with the head in the free columns at ${w}x${h}, grid ${gw}`, () => {
      const f = frame(w, h, { x, y: 24, w: gw }, IMG, UNIT)
      expect(f.x).toBeLessThanOrEqual(0); expect(f.x + f.scale).toBeGreaterThanOrEqual(w - 0.01)
      expect(f.y).toBeLessThanOrEqual(0); expect(f.y + (f.scale * IMG.h) / IMG.w).toBeGreaterThanOrEqual(h - 0.01)
      const head = f.x + UNIT.head * f.scale; expect(head).toBeGreaterThan(x + gw * 0.1); expect(head).toBeLessThan(x + gw * 0.62)
      expect(f.y + UNIT.eyes * f.scale).toBeGreaterThan(24 + 112)
    })
  }
  it('covers a small window without a grid', () => { const f = frame(600, 900, null, IMG, UNIT); expect(f.scale).toBeGreaterThanOrEqual(600); expect((f.scale * IMG.h) / IMG.w).toBeGreaterThanOrEqual(899) })
})
describe('Hangar Unit: the show', () => {
  const run = (s, secs, now, facts) => { for (let i = 0; i < secs * 30; i++) step(s, 1 / 30, now, facts) }
  it('starts dark, ignites, and shows every moment', () => { expect(act(0)).toBe('dark'); expect(act(2)).toBe('ignite'); expect([...new Set(Array.from({ length: LOOP * 10 }, (_, i) => act(4 + i / 10)))].sort()).toEqual(['alert', 'flare', 'quiet', 'vent']) })
  it('lights the eyes, dims them while the companion rests, and answers when a session wakes', () => {
    const s = { eyes: 0, flare: 0, steam: 0, alert: 0, weld: 0 }; run(s, 1, 'dark', { asleep: true }); expect(s.eyes).toBeLessThan(0.05)
    run(s, 3, 'ignite', { asleep: true }); expect(s.eyes).toBeGreaterThan(0.9); run(s, 6, 'quiet', { asleep: true }); expect(s.eyes).toBeLessThan(0.9); expect(s.flare).toBeLessThan(0.05)
    run(s, 1, 'quiet', { asleep: false }); expect(s.flare).toBeGreaterThan(0.6); run(s, 6, 'quiet', { asleep: false }); expect(s.eyes).toBeGreaterThan(0.98); expect(s.flare).toBeLessThan(0.05)
  })
})
