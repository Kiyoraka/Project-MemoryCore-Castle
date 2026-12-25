import { describe, expect, it } from 'vitest'
import { restoreDraft } from './composer.js'

describe('a line that did not go in', () => {
  it('comes back in front of what was typed since', () => {
    expect(restoreDraft('first', '')).toBe('first')
    expect(restoreDraft('first', '  ')).toBe('first')
    expect(restoreDraft('first', 'second')).toBe('first\nsecond')
  })
})
