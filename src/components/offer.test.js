import { describe, expect, it } from 'vitest'
import { buyerPays, emptyOffer, offerProblem, priceCents } from './offer.js'

describe('the offer sheet', () => {
  it('reads a price in US dollars and adds his share on top', () => {
    expect([priceCents('2'), priceCents('2.5'), priceCents('2.50'), priceCents('2.505'), priceCents('-1'), priceCents('abc')]).toEqual([200, 250, 250, null, null, null])
    expect(buyerPays(1000)).toBe(1100) // the seller's 10 stays theirs; the buyer pays 11
    expect(buyerPays(null)).toBe(null)
  })

  it('says what stops an offer, and lets a complete one go to review', () => {
    const o = { ...emptyOffer({ kind: 'theme', id: 'aurora', title: 'Aurora' }) }
    expect(offerProblem(o)).toMatch(/price/)
    o.priceUsd = '2'
    expect(offerProblem(o)).toMatch(/few words/)
    o.words = 'A night sky theme.'
    expect(offerProblem(o)).toMatch(/pictures/)
    o.pictures = ['a.png']
    expect(offerProblem(o)).toBe('')
    // paid only in points: it still names a dollar price (its points are the dollars x 100)
    expect(offerProblem({ ...o, priceUsd: '', paidBy: 'points' })).toMatch(/price/)
    expect(offerProblem({ ...o, priceUsd: '3', paidBy: 'points' })).toBe('')
    expect(offerProblem(emptyOffer(null))).toMatch(/Choose/)
  })
})
