import { describe, expect, it, vi } from 'vitest'

const sent = []
vi.mock('../api/castle.js', () => ({ problemReport: vi.fn(async (...args) => sent.push(args)) }))

import { catchProblems, mayReport, report, wordsOf } from './problems.js'

describe('the problems the page meets', () => {
  it('says an error in a few words, never a whole object', () => {
    expect(wordsOf(new TypeError('x is undefined'))).toBe('TypeError: x is undefined')
    expect(wordsOf('plain words')).toBe('plain words')
    expect(wordsOf(null)).toBe('Something went wrong.')
    expect(wordsOf({ message: 'odd' })).toBe('Error: odd')
    expect(wordsOf(new Error('y'.repeat(900))).length).toBe(500)
  })

  it('reports the same message at most once a minute', () => {
    const memory = new Map()
    expect(mayReport('a', 0, memory)).toBe(true)
    expect(mayReport('a', 30_000, memory)).toBe(false)
    expect(mayReport('b', 30_000, memory)).toBe(true)
    expect(mayReport('a', 61_000, memory)).toBe(true)
  })

  it('catches Vue errors, uncaught errors and promises nobody caught', () => {
    sent.length = 0
    const app = { config: {} }
    const target = new EventTarget()
    catchProblems(app, () => 'library', target)
    const quiet = vi.spyOn(console, 'error').mockImplementation(() => {})
    app.config.errorHandler(new Error('render broke'), null, 'render')
    const err = new Event('error')
    err.error = new Error('window broke')
    target.dispatchEvent(err)
    const rej = new Event('unhandledrejection')
    rej.reason = new Error('promise broke')
    target.dispatchEvent(rej)
    quiet.mockRestore()
    expect(sent.map((s) => [s[0], s[1], s[2]])).toEqual([
      ['page', 'Error: render broke', 'library'],
      ['page', 'Error: window broke', 'library'],
      ['page', 'Error: promise broke', 'library'],
    ])
  })

  it('never throws when the core is missing', () => {
    expect(() => report('pack', 'x', 'rider-caster')).not.toThrow()
  })
})
