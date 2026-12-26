import { describe, expect, it } from 'vitest'
import { LOOP, drive, frame } from './layout.js'
import { CAR, IMG } from './effects.js'
describe('Apex Night', () => {
  for (const [w, h] of [[1366, 725], [1512, 816], [1920, 1037], [1100, 900], [2560, 1300]]) {
    it(`fills the whole screen at ${w}x${h}, the near lamp in the open middle, the road at the bottom`, () => {
      const f = frame(w, h, null, IMG, CAR), tall = (f.scale * IMG.h) / IMG.w, lamp = f.x + CAR.lamp * f.scale
      expect(f.x).toBeLessThanOrEqual(0); expect(f.x + f.scale).toBeGreaterThanOrEqual(w); expect(f.y).toBeLessThanOrEqual(0); expect(f.y + tall).toBeCloseTo(h, 3)
      expect(lamp).toBeGreaterThan(w * 0.5); expect(lamp).toBeLessThan(w * 0.62); expect(f.y + CAR.road * f.scale).toBeLessThan(h * 0.8)
    })
  }
  it('shows all three moments in one loop', () => { const seen = new Set(Array.from({ length: LOOP * 4 }, (_, i) => drive(i / 4))); expect([...seen].sort()).toEqual(['flicker', 'high-beam', 'quiet']); expect(drive(LOOP + 5)).toBe(drive(5)) })
})
