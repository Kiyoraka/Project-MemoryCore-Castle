import { describe, expect, it } from 'vitest'
import { CLI_TABS, dots, firstTab, listLine, modelOptions } from './models.js'

describe('Settings > Models', () => {
  it('has a tab per CLI and opens the one in use', () => {
    expect(CLI_TABS.map((t) => t.id)).toEqual(['claude', 'codex', 'gemini', 'grok'])
    expect([firstTab('codex'), firstTab(undefined), firstTab('other')]).toEqual(['codex', 'claude', 'claude'])
  })

  it('lights the catalog dots by rank', () => {
    expect(dots(4)).toEqual([true, true, true, true, false])
    expect(dots(0).every((d) => !d)).toBe(true)
    expect(dots(9).filter(Boolean)).toHaveLength(5)
  })

  it('keeps a model the member picked even when the catalog no longer lists it', () => {
    const models = [{ id: 'opus', name: 'Opus' }]
    expect(modelOptions(models, 'opus')).toEqual([{ value: 'opus', label: 'Opus' }])
    expect(modelOptions(models, 'claude-old-1')[0]).toEqual({ value: 'claude-old-1', label: 'claude-old-1' })
  })

  it('says why the list is short, or that it was not fetched yet', () => {
    expect(listLine({ fixed: true })).toMatch(/own default/)
    expect(listLine({ problem: 'The model list could not be fetched just now.' })).toMatch(/could not be fetched/)
    expect(listLine({ fetched: false })).toBe('Not fetched yet')
    expect(listLine({ fetched: true })).toBe('')
  })
})
