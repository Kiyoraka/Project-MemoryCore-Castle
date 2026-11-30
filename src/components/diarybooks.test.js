import { describe, expect, it } from 'vitest'
import { BOOK_EMPTY, BOOKS, filterShelves, isBookPage, pageToKeep } from './diarybooks.js'

const shelves = [
  {
    name: '2026-12',
    pages: [
      { file: 'diary/2026-12/2026-12-01.md', title: 'The Forge Learns to Wait', date: '2026-12-01' },
      { file: 'diary/2026-12/2026-12-02.md', title: 'Three Books on the Shelf', date: '2026-12-02' },
    ],
  },
  {
    name: '2026-11',
    pages: [{ file: 'diary/2026-11/2026-11-30.md', title: 'A Quiet Sunday', date: '2026-11-30' }],
  },
]

describe('the three books', () => {
  it('has a word for every empty book', () => {
    expect(BOOKS).toEqual(['decision', 'lesson', 'topic'])
    for (const book of BOOKS) expect(BOOK_EMPTY[book]).toMatch(/^No /)
  })

  it('knows a book page by its key', () => {
    expect(isBookPage('db/decision/12')).toBe(true)
    expect(isBookPage('db/lesson/3')).toBe(true)
    expect(isBookPage('db/topic/git')).toBe(true)
  })

  it('does not take a diary, project or other database page for a book page', () => {
    expect(isBookPage('diary/2026-12/2026-12-01.md')).toBe(false)
    expect(isBookPage('projects/castle.md')).toBe(false)
    expect(isBookPage('db/diary/2026-12-01')).toBe(false)
    expect(isBookPage('notes/db/decision/1')).toBe(false)
    expect(isBookPage('')).toBe(false)
    expect(isBookPage(undefined)).toBe(false)
    expect(isBookPage(null)).toBe(false)
  })
})

describe('filtering the shelves', () => {
  it('gives the shelves back as they are for an empty or blank box', () => {
    expect(filterShelves(shelves, '')).toBe(shelves)
    expect(filterShelves(shelves, '   ')).toBe(shelves)
    expect(filterShelves(shelves, undefined)).toBe(shelves)
  })

  it('finds pages by title, in any case', () => {
    const got = filterShelves(shelves, 'BOOKS')
    expect(got).toHaveLength(1)
    expect(got[0].pages.map((p) => p.title)).toEqual(['Three Books on the Shelf'])
    expect(filterShelves(shelves, '  quiet ')[0].pages[0].title).toBe('A Quiet Sunday')
  })

  it('finds pages by date', () => {
    const got = filterShelves(shelves, '2026-12-01')
    expect(got.map((s) => s.name)).toEqual(['2026-12'])
    expect(got[0].pages.map((p) => p.date)).toEqual(['2026-12-01'])
    expect(filterShelves(shelves, '2026-11')[0].pages[0].date).toBe('2026-11-30')
  })

  it('drops a shelf left with no page, and keeps the shelf around the pages it found', () => {
    const got = filterShelves(shelves, 'forge')
    expect(got).toEqual([{ name: '2026-12', pages: [shelves[0].pages[0]] }])
    expect(filterShelves(shelves, 'nothing like this')).toEqual([])
  })

  it('does not change the shelves it filters', () => {
    filterShelves(shelves, 'forge')
    expect(shelves[0].pages).toHaveLength(2)
  })

  it('reads a page with no date without failing', () => {
    expect(filterShelves([{ name: 'Topics', pages: [{ file: 'db/topic/git', title: 'git' }] }], 'git')[0].pages).toHaveLength(1)
  })
})

describe('the page kept through a refresh', () => {
  it('keeps a book page open though it is not on the diary shelves', () => {
    const decision = { file: 'db/decision/7', title: 'Why the database' }
    expect(pageToKeep(decision, shelves)).toBe(decision)
    expect(pageToKeep(decision, [])).toBe(decision)
  })

  it('keeps a diary page still on the shelves, as the fresh page', () => {
    const open = { file: 'diary/2026-12/2026-12-02.md', title: 'old title' }
    expect(pageToKeep(open, shelves)).toBe(shelves[0].pages[1])
  })

  it('keeps nothing when the open diary page has vanished, or nothing was open', () => {
    expect(pageToKeep({ file: 'diary/2026-10/2026-10-01.md', title: 'Gone' }, shelves)).toBeUndefined()
    expect(pageToKeep(null, shelves)).toBeNull()
  })
})
