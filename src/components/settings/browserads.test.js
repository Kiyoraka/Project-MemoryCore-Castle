import { describe, expect, it } from 'vitest'
import { adsLine, learnedLine, ownLines, ownText, sameList } from './browserads.js'

const on = (extra = {}) => ({ on: true, learned: [], watched: 0, blocked: 0, ...extra })

describe("the browser's Block ads row", () => {
  it('says what it does while off, that nothing is fetched, and that it waits for new pages', () => {
    expect(adsLine(null, false)).toMatch(/ads and trackers/)
    expect(adsLine(null, false)).toMatch(/No list is fetched/)
    expect(adsLine(null, false)).toMatch(/opened after/)
  })

  it('says so when nothing is learned yet', () => {
    expect(adsLine(on(), true)).toBe('Nothing learned from your browsing yet. 0 requests refused since Castle opened.')
  })

  it('counts what was learned, what is watched and what was refused', () => {
    expect(adsLine(on({ learned: ['a.example'], watched: 3, blocked: 1 }), true)).toBe('1 site learned from your browsing, 3 more being watched. 1 request refused since Castle opened.')
    expect(adsLine(on({ learned: ['a.example', 'b.example'], blocked: 1203 }), true)).toBe('2 sites learned from your browsing. 1,203 requests refused since Castle opened.')
  })

  it('names the learned sites and cuts a long list', () => {
    expect(learnedLine(['a.example', 'b.example'])).toBe('Learned: a.example, b.example.')
    expect(learnedLine(['a.example', 'b.example', 'c.example'], 2)).toBe('Learned: a.example, b.example and 1 more.')
  })
})

describe("the member's own lists", () => {
  it('reads one site per line and leaves blank lines out', () => {
    expect(ownLines(' a.example \r\n\n b.example\n')).toEqual(['a.example', 'b.example'])
    expect(ownLines('')).toEqual([])
  })

  it('writes a list back as the text it came from', () => {
    expect(ownText(['a.example', 'b.example'])).toBe('a.example\nb.example')
    expect(ownLines(ownText(['a.example', 'b.example']))).toEqual(['a.example', 'b.example'])
    expect(ownText(undefined)).toBe('')
  })

  it('knows when the box differs from what is kept', () => {
    expect(sameList(['a.example'], ['a.example'])).toBe(true)
    expect(sameList(['a.example'], [])).toBe(false)
    expect(sameList([], undefined)).toBe(true)
  })
})
