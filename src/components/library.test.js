import { describe, expect, it } from 'vitest'
import { earnedLines, filterBooks, githubStep, hasEarnings, keepState, moneyWords, pointsText, previewLine, priceOf, shelvesOf, chatgptLabel, chatgptLabels, chatgptShelves, isChatgptShelf, spineColour } from './library.js'

const books = [
  { shelf: 'pattern', title: 'Keys cannot destroy', excerpt: 'an agent key' },
  { shelf: 'pattern', title: 'Retry with care', excerpt: 'backoff' },
  { shelf: 'architecture', title: 'Static live demo', summary: 'alive without a server' },
]

describe('the library', () => {
  it('counts its shelves, all first', () => {
    expect(shelvesOf(books)).toEqual([
      { key: '', label: 'All', count: 3 },
      { key: 'pattern', label: 'Pattern', count: 2 },
      { key: 'architecture', label: 'Architecture', count: 1 },
    ])
    expect(shelvesOf(books, { pattern: 'Patterns' })[1].label).toBe('Patterns')
  })
  it('filters by shelf and every word of the search', () => {
    expect(filterBooks(books, 'pattern').length).toBe(2)
    expect(filterBooks(books, '', 'without server').map((b) => b.title)).toEqual(['Static live demo'])
    expect(filterBooks(books, 'pattern', 'server')).toEqual([])
  })
  it('says when a Spiral book is only a preview', () => {
    expect(previewLine({ preview: false }, false)).toBe('')
    expect(previewLine({ preview: true, joinToRead: true }, false)).toContain('free')
    expect(previewLine({ preview: true, previewWords: 100, wordCount: 1000 }, false)).toContain('sign in')
    expect(previewLine({ preview: true, previewWords: 100, wordCount: 1000 }, true)).toContain('not on your shelf')
  })
  it('prices a card', () => {
    expect(priceOf({ free: true })).toBe('Free')
    expect(priceOf({ priceCents: 300, currency: 'usd' })).toBe('$3.00')
    expect(priceOf({ priceCents: 1000, currency: 'myr' })).toBe('10.00 MYR')
  })
  it('offers to keep a whole Spiral book, says when it is kept, and when a newer edition came', () => {
    const book = { ref: 'architecture/books/keys', body: '# Keys', preview: false, updatedAt: '2026-11-15' }
    expect(keepState(book, {})).toBe('keep')
    expect(keepState(book, { 'architecture/books/keys': '2026-11-15' })).toBe('kept')
    expect(keepState(book, { 'architecture/books/keys': '2026-11-01' })).toBe('update')
    expect(keepState({ ...book, preview: true }, {})).toBe('none')
    expect(keepState({ ...book, body: ' ' }, {})).toBe('none')
    expect(keepState(null, {})).toBe('none')
  })

  it('says the balance in words', () => {
    expect(pointsText(1234)).toBe('1,234 points')
    expect(pointsText(1)).toBe('1 point')
    expect(pointsText(0)).toBe('0 points')
    expect(pointsText(null)).toBe('')
    expect(pointsText(undefined)).toBe('')
  })

  it('lists where the points came from, newer sources by their own name', () => {
    expect(
      earnedLines([
        { source: 'welcome', points: 50 },
        { source: 'stars', points: 120 },
        { source: 'pulls', points: 1000 },
        { source: 'received', points: 5 },
        { source: 'forks', points: 0 },
      ]),
    ).toEqual(['Welcome gift: 50', 'Stars on your repos: 120', 'Merged pull requests: 1,000', 'Received for your books: 5'])
    expect(earnedLines([{ source: 'spent', points: -100 }, { source: 'gifts', points: 3 }])).toEqual(['Spent on research: -100', 'Gifts: 3'])
    expect(earnedLines(undefined)).toEqual([])
    expect(earnedLines(null)).toEqual([])
  })

  it('shows the GitHub step only when the card and the Portfolio allow it', () => {
    const card = { signedIn: true, card: 'active', github: { available: true, linked: false, login: null } }
    expect(githubStep(card)).toBe('link')
    expect(githubStep({ ...card, github: { available: true, linked: true, login: 'Kiyoraka' } })).toBe('linked')
    expect(githubStep({ ...card, github: { available: false, linked: false } })).toBe('hidden')
    expect(githubStep({ ...card, github: undefined })).toBe('hidden')
    expect(githubStep({ ...card, signedIn: false })).toBe('hidden')
    expect(githubStep({ ...card, card: 'inactive' })).toBe('hidden')
    expect(githubStep(null)).toBe('hidden')
  })

  it('says money in its own currency and knows a card that has sold something', () => {
    expect(moneyWords(6180, 'myr')).toBe('RM 61.80')
    expect(moneyWords(-2060, 'myr')).toBe('-RM 20.60')
    expect(moneyWords(123456, 'usd')).toBe('USD 1,234.56')
    expect(moneyWords(500, 'jpy')).toBe('JPY 5.00')
    expect(moneyWords(undefined)).toBe('')
    expect(hasEarnings({ inCents: 0, outCents: 0, leftCents: 0, rows: [], other: [] })).toBe(false)
    expect(hasEarnings({ inCents: 0, outCents: 0, leftCents: 0, rows: [], other: [{ currency: 'usd', inCents: 1000 }] })).toBe(true)
    expect(hasEarnings({ inCents: 1030, rows: [{}] })).toBe(true)
    expect(hasEarnings(null)).toBe(false)
  })
})

describe('the shelves brought from ChatGPT', () => {
  const books = [
    { id: 1, shelf: 'from-chatgpt-code', title: 'Fatal error mysqli fix' },
    { id: 2, shelf: 'from-chatgpt-research', title: 'Turun Akses Ilmu' },
    { id: 3, shelf: 'general', title: 'My own notes' },
    { id: 4, shelf: 'from-chatgpt-code', title: 'Flutter App Cost Estimate' },
    { id: 5, shelf: 'from-chatgpt', title: 'Unsorted chat' },
  ]
  it('knows a ChatGPT shelf and names it in words', () => {
    expect(isChatgptShelf('from-chatgpt-code') && isChatgptShelf('from-chatgpt')).toBe(true)
    expect(isChatgptShelf('from-chatgptish') || isChatgptShelf('general') || isChatgptShelf(undefined)).toBe(false)
    expect(chatgptLabel('from-chatgpt-health-food')).toBe('From ChatGPT - Health Food')
    expect(chatgptLabel('from-chatgpt')).toBe('From ChatGPT')
    expect(chatgptLabels(books)).toEqual({ 'from-chatgpt-code': 'From ChatGPT - Code', 'from-chatgpt-research': 'From ChatGPT - Research', 'from-chatgpt': 'From ChatGPT' })
  })
  it("groups its books by shelf, and leaves the member's own shelves alone", () => {
    const s = chatgptShelves(books)
    expect(s.map((x) => [x.key, x.books.map((b) => b.id)])).toEqual([['from-chatgpt', [5]], ['from-chatgpt-code', [1, 4]], ['from-chatgpt-research', [2]]])
  })
  it('gives each spine a steady colour', () => {
    expect(spineColour('Turun Akses Ilmu')).toBe(spineColour('Turun Akses Ilmu'))
    expect(spineColour('')).toMatch(/^#[0-9a-f]{6}$/)
  })
})
