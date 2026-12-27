import { describe, expect, it } from 'vitest'
import { asksInLog } from './logasks.js'

describe('a question only the Log can answer', () => {
  it('knows the first steps of Codex and Gemini', () => {
    expect(asksInLog('codex', ['  Folder access', '  Trust this folder? Codex can read, edit, and run files here', '› 1. Trust and continue'])).toBe('first-steps')
    expect(asksInLog('gemini', ['Welcome to Antigravity CLI!', '', 'Choose your color scheme:'])).toBe('first-steps')
    expect(asksInLog('gemini', [' Terms of Service & Data Use', ' > [x] Yes, I agree to help improve', ...Array(20).fill('')])).toBe('first-steps')
  })
  it("knows Gemini's folder question by its own words, never by the word trust in the talk", () => {
    expect(asksInLog('gemini', ['Do you trust the contents of this project?', '> Yes, I trust this folder', '  No, exit'])).toBe('first-steps')
    expect(asksInLog('gemini', ['  Do you trust me to rename them all?', '', '> '])).toBe('')
  })
  it('knows an approval at the bottom, never the same words in the talk above', () => {
    expect(asksInLog('codex', ['Allow command?', '› 1. Yes, proceed'])).toBe('approval')
    expect(asksInLog('codex', ['please approve it', ...Array(20).fill('')])).toBe('')
  })
  it('says nothing for a quiet screen or a program with a reader of its own', () => {
    expect(asksInLog('gemini', ['> hello', ''])).toBe('')
    expect(asksInLog('claude', ['Trust this folder?'])).toBe('')
    expect(asksInLog('codex', null)).toBe('')
  })
})
