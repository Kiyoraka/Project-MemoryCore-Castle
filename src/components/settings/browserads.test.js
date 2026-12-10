import { describe, expect, it } from 'vitest'
import { adsLine } from './browserads.js'

const on = (extra = {}) => ({ on: true, hosts: 0, updated: null, blocked: 0, problem: null, ...extra })

describe("the browser's Block ads row", () => {
  it('says what it does while off, and that it waits for new pages', () => {
    expect(adsLine(null, false)).toMatch(/ad, tracker and adult/)
    expect(adsLine(null, false)).toMatch(/opened after/)
  })

  it('says it is fetching the list before it has one', () => {
    expect(adsLine(on(), true)).toMatch(/Fetching/)
  })

  it('says what went wrong when the list could not be fetched', () => {
    expect(adsLine(on({ problem: 'The ad list could not be fetched. Castle tries again later.' }), true)).toMatch(/could not be fetched/)
  })

  it('counts the hosts listed and the requests refused', () => {
    const line = adsLine(on({ hosts: 214733, updated: 1765411200, blocked: 1 }), true)
    expect(line).toMatch(/214,733 hosts/)
    expect(line).toMatch(/1 request refused/)
    expect(adsLine(on({ hosts: 5, updated: 1765411200, blocked: 12 }), true)).toMatch(/12 requests refused/)
  })
})
