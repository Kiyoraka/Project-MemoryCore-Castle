import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { CORE_DIR, PAGE_DIR, companyProblem, withCompany } from './company-overlay.mjs'

describe("a special edition's company features", () => {
  it('needs a folder with both halves', () => {
    expect(companyProblem('', true, true)).toMatch(/needs the private company folder/)
    expect(companyProblem('x', false, true)).toMatch(/no core\//)
    expect(companyProblem('x', true, false)).toMatch(/no page\//)
    expect(companyProblem('x', true, true)).toBe('')
  })

  it('builds with the company feature once, beside the others', () => {
    expect(withCompany('official')).toBe('official,company')
    expect(withCompany('official,company')).toBe('official,company')
    expect(withCompany('')).toBe('company')
  })

  it('never lets the copied parts into the repo', () => {
    const ignore = readFileSync('.gitignore', 'utf8').split(/\r?\n/)
    expect(ignore).toContain(`${CORE_DIR}/`)
    expect(ignore).toContain(`${PAGE_DIR}/`)
  })
})
