import { describe, expect, it } from 'vitest'
import { askingOf, doorOf, fitted, freshCount, sentLine, stateOf, voicesLine } from './reports.js'

const went = (state, more = {}) => ({ number: 12, state, ...more })

describe('a report on the page', () => {
  it('has a state in plain words', () => {
    expect(stateOf({ number: null }).word).toBe('Waiting')
    expect(stateOf(went({ is: 'sent' })).word).toBe('Sent')
    expect(stateOf(went({ is: 'seen' })).word).toBe('Seen')
    expect(stateOf(went({ is: 'fixed', version: '0.18.1' }))).toEqual({ word: 'Fixed in 0.18.1', tone: 'good' })
    expect(stateOf(went({ is: 'fixed', version: null })).word).toBe('Fixed in the next Castle')
    expect(stateOf(went({ is: 'closed' })).word).toBe('Closed')
    expect(stateOf(went(undefined)).word).toBe('Sent')
  })

  it('says what became of it', () => {
    expect(sentLine({ number: null, problem: 'Sign in to GitHub first.' })).toBe('Kept here, and it goes when it can. Sign in to GitHub first.')
    expect(sentLine(went({ is: 'sent' }))).toBe('Sent. Thank you.')
    expect(sentLine(went({ is: 'sent' }, { pictureLeft: true }))).toContain('picture')
    expect(sentLine(went({ is: 'sent' }, { plusOne: true }))).toContain('counted')
    expect(sentLine(went({ is: 'fixed', version: '0.18.1' }, { plusOne: true }))).toContain('0.18.1')
  })

  it('counts what is new, and the others only when there are any', () => {
    expect(freshCount([{ fresh: true }, {}, { fresh: true }])).toBe(2)
    expect(freshCount(null)).toBe(0)
    expect(voicesLine({ voices: 1 })).toBe('')
    expect(voicesLine({ voices: 14 })).toBe('14 members met this')
  })
})

describe('asking', () => {
  it('asks the first time, then as the member chose, and never after never', () => {
    expect([askingOf(''), askingOf(undefined), askingOf('ask'), askingOf('itself'), askingOf('never')]).toEqual(['first', 'first', 'card', 'countdown', ''])
  })

  it('knows what is missing before GitHub', () => {
    expect(doorOf(null)).toBe('')
    expect(doorOf({ program: true, name: 'rin' })).toBe('')
    expect(doorOf({ program: true, name: null })).toBe('signin')
    expect(doorOf({ program: false, name: null })).toBe('program')
  })

  it('makes a large picture smaller, whole', () => {
    expect(fitted(4400, 2200)).toEqual({ width: 2200, height: 1100 })
    expect(fitted(800, 600)).toEqual({ width: 800, height: 600 })
  })
})
