import { describe, expect, it } from 'vitest'
import { CEO_KEY_NEEDED, needsCeoKey, passwordProblem, stepAfter } from './editionGate.js'

describe('the gate of an edition with its own database', () => {
  it('asks for the CEO key only when the core says this PC has none', () => {
    expect(needsCeoKey(CEO_KEY_NEEDED)).toBe(true)
    expect(needsCeoKey(new Error(CEO_KEY_NEEDED))).toBe(true)
    expect(needsCeoKey('This Google account is not this company\'s CEO.')).toBe(false)
    expect(needsCeoKey(null)).toBe(false)
  })

  it('changes a first password before anything opens', () => {
    expect(stepAfter({ member: { mustChange: true } })).toBe('change')
    expect(stepAfter({ member: { mustChange: false } })).toBe('open')
    expect(stepAfter(null)).toBe('open')
  })

  it('checks a chosen password the way the core does, and that it was typed twice alike', () => {
    expect(passwordProblem('aina', 'short1', 'short1')).toMatch(/at least 10/)
    expect(passwordProblem('aina', 'onlyletterslong', 'onlyletterslong')).toMatch(/letter and a digit/)
    expect(passwordProblem('aina', 'Aina2026-garden', 'Aina2026-garden')).toMatch(/sign-in name/)
    expect(passwordProblem('aina', 'blue-river-42x', 'blue-river-42y')).toMatch(/not the same/)
    expect(passwordProblem('aina', 'blue-river-42x', 'blue-river-42x')).toBe('')
    expect(passwordProblem('aina', "blue'river-42x", "blue'river-42x")).toMatch(/may not hold/)
  })
})
