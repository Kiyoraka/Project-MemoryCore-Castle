import { describe, expect, it } from 'vitest'
import { FIRST_WAVE, EVENT_GAPS, hullAfterHit, nextGap, rollWave, shouldRun, shouldTurn, sunOnScreen, SUN } from './cockpit.js'

describe('the cockpit flight', () => {
  it('runs only when Moving wallpapers is on, on HOME, in a visible window that is in front', () => {
    const all = { enabled: true, visible: true, awake: true, focused: true }
    expect(shouldRun(all)).toBe(true)
    expect(shouldRun({ ...all, enabled: false })).toBe(false)
    expect(shouldRun({ ...all, visible: false })).toBe(false)
    expect(shouldRun({ ...all, awake: false })).toBe(false)
    expect(shouldRun()).toBe(false)
  })

  it('rests while another window is in front', () => {
    expect(shouldRun({ enabled: true, visible: true, awake: true, focused: false })).toBe(false)
    expect(shouldRun({ enabled: true, visible: true, awake: true })).toBe(false)
  })

  it('holds still when Windows asks for less motion', () => {
    expect(shouldRun({ enabled: true, visible: true, awake: true, focused: true, calm: true })).toBe(false)
  })

  it('rests while the graphics card has lost its context', () => {
    expect(shouldRun({ enabled: true, visible: true, awake: true, focused: true, lost: true })).toBe(false)
  })

  it('turns the card pages only on HOME, in a visible window that is in front', () => {
    const all = { visible: true, awake: true, focused: true }
    expect(shouldTurn(all)).toBe(true)
    expect(shouldTurn({ ...all, visible: false })).toBe(false)
    expect(shouldTurn({ ...all, awake: false })).toBe(false)
    expect(shouldTurn({ ...all, focused: false })).toBe(false)
    expect(shouldTurn()).toBe(false)
  })

  it('flies straight first, then rolls in a wave that eases in and out, then flies straight again', () => {
    const half = () => 0.5
    let { state, env } = rollWave(FIRST_WAVE, 5, half)
    expect(env).toBe(0)
    ;({ state, env } = rollWave(state, 7, half))
    expect(state.on).toBe(true)
    expect(state.dur).toBe(13)
    expect(env).toBe(0)
    ;({ env } = rollWave(state, 7 + 6.5, half))
    expect(env).toBeCloseTo(1)
    ;({ state, env } = rollWave(state, 7 + 13, half))
    expect(state.on).toBe(false)
    expect(env).toBe(0)
    expect(state.next).toBe(20 + 28)
  })

  it('keeps every roll between 10 and 16 s and every pause between 18 and 38 s', () => {
    for (const r of [0, 0.999]) {
      const { state } = rollWave(FIRST_WAVE, 7, () => r)
      expect(state.dur).toBeGreaterThanOrEqual(10)
      expect(state.dur).toBeLessThan(16)
      const after = rollWave(state, 7 + state.dur, () => r).state
      expect(after.next - (7 + state.dur)).toBeGreaterThanOrEqual(18)
      expect(after.next - (7 + state.dur)).toBeLessThan(38)
    }
  })

  it('puts the sun just past the right edge and turns it with the sky', () => {
    expect(sunOnScreen(0, 0)).toEqual(SUN)
    const [x, y] = sunOnScreen(Math.PI / 2, 0)
    expect(x).toBeCloseTo(-SUN[1])
    expect(y).toBeCloseTo(SUN[0])
  })

  it('takes 1-4 % off the hull and never goes below 62 %', () => {
    expect(hullAfterHit(100, () => 0)).toBe(99)
    expect(hullAfterHit(100, () => 0.999)).toBe(96)
    expect(hullAfterHit(63, () => 0.999)).toBe(62)
  })

  it('spaces the automatic events within their gaps', () => {
    for (const kind of Object.keys(EVENT_GAPS)) {
      const [low, high] = EVENT_GAPS[kind]
      expect(nextGap(kind, () => 0)).toBe(low)
      expect(nextGap(kind, () => 0.999)).toBeLessThan(high)
    }
  })
})

import { steer } from './cockpit.js'

describe('turning to a new heading', () => {
  it('never jumps the turn rate, so the bank never snaps', () => {
    let turn = { yaw: 0, rate: 0 }
    let worst = 0
    let target = 4.5
    for (let i = 0; i < 30 * 30; i++) {
      if (i === 30 * 6) target = 0 // the heading resets mid-turn, like the real event
      const before = turn.rate
      turn = steer(turn, target, 1 / 30)
      worst = Math.max(worst, Math.abs(turn.rate - before))
    }
    // the bank is 6 x the turn rate: the old easing tilted the view 4.5 * 0.35 * 6 = 9.5 deg in one
    // frame; now it moves well under a quarter of a degree per frame
    expect(worst * 6).toBeLessThan(0.2)
  })

  it('still reaches the new heading and settles', () => {
    let turn = { yaw: 0, rate: 0 }
    for (let i = 0; i < 30 * 30; i++) turn = steer(turn, 3, 1 / 30)
    expect(turn.yaw).toBeCloseTo(3, 1)
    expect(Math.abs(turn.rate)).toBeLessThan(0.01)
  })
})
