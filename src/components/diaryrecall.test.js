import { describe, expect, it } from 'vitest'
import { pageOf, recallBy, recallDay, recallPiece } from './diaryrecall.js'

describe('DIARY > Find a memory', () => {
  it('says the day, or Earlier for a page with no date', () => {
    expect(recallDay('2026-11-17')).toBe('Tue 17 Nov 2026')
    expect(recallDay(null)).toBe('Earlier')
  })

  it('says what found a day: its words, the meaning, or both', () => {
    expect(recallBy(['build', 'passed'])).toBe('by: build, passed')
    expect(recallBy(['meaning'])).toBe('by meaning')
    expect(recallBy(['build', 'meaning'])).toBe('by: build · and by meaning')
    expect(recallBy([])).toBe('')
  })

  it('shows the piece of the page without its markdown marks', () => {
    expect(recallPiece('# Daily Diary - November 8, 2026 ## Session 1 - The garden **We** planned `beds`.')).toBe('Daily Diary - November 8, 2026 Session 1 - The garden We planned beds.')
    expect(recallPiece('issue #12 stays, C# too')).toBe('issue #12 stays, C# too')
    expect(recallPiece(undefined)).toBe('')
  })
  it('opens a found day as the reader opens any page', () => {
    expect(pageOf({ file: 'db/diary/7.md', title: 'The green tests', date: '2026-11-02', by: [] })).toEqual({ file: 'db/diary/7.md', title: 'The green tests', date: '2026-11-02' })
  })
})
