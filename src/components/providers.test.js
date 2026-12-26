import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { PROVIDERS, drawsItself, offeredProviders, providerLabel, readsClaudeScreen, cardWords, signsInWith } from './providers.js'

describe('providers', () => {
  it('holds the same four ids, in the same order, as Rust', () => {
    const rust = readFileSync(new URL('../../src-tauri/src/settings.rs', import.meta.url), 'utf8')
    // the arms of `Cli::id`, up to the end of its match
    const arms = rust.split('pub const fn id(self)')[1].split('}')[0]
    const ids = [...arms.matchAll(/=> "(\w+)"/g)].map((m) => m[1])
    expect(ids).toEqual(['claude', 'codex', 'gemini', 'grok'])
    expect(PROVIDERS.map((p) => p.id)).toEqual(ids)
  })

  it('has a sign-in button of its own only for the two with no Log sign-in Castle knows', () => {
    expect(PROVIDERS.map((p) => signsInWith(p.id))).toEqual(['', '', 'Google', 'xAI'])
  })

  it('names each provider, and an unknown one as it is', () => {
    expect(PROVIDERS.map((p) => providerLabel(p.id))).toEqual(['Claude Code', 'Codex', 'Gemini', 'Grok'])
    expect(providerLabel('other')).toBe('other')
  })

  it('offers Claude Code, Codex and Gemini, and keeps a current Grok in the list', () => {
    expect(offeredProviders('claude', false).map((p) => p.id)).toEqual(['claude', 'codex', 'gemini'])
    expect(offeredProviders('grok', false).map((p) => p.id)).toEqual(['claude', 'codex', 'gemini', 'grok'])
    expect(offeredProviders('claude', true).map((p) => p.id)).toEqual(['claude', 'codex'])
    expect(offeredProviders('gemini', true).map((p) => p.id)).toEqual(['claude', 'codex', 'gemini'])
  })

  it('gives a new provider the plain message box', () => {
    for (const cli of ['gemini', 'grok']) {
      expect(readsClaudeScreen(cli)).toBe(false)
      expect(drawsItself(cli)).toBe(false)
    }
    expect(readsClaudeScreen('claude')).toBe(true)
    expect(drawsItself('codex')).toBe(true)
  })
})

describe('the Setup cards', () => {
  it('has words for every app, and says which draw by themselves', () => {
    for (const p of PROVIDERS) expect(cardWords(p.id)).not.toBe('')
    expect(cardWords('codex')).toContain('Draws pictures by itself')
    expect(cardWords('gemini')).toContain('ChatGPT key')
    expect(cardWords('nobody')).toBe('')
  })
})
