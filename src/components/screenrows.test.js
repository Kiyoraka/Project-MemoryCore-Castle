import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { lastRows } from './screenrows.js'

const screen = (words, rows) => {
  const all = [...words, ...Array(rows - words.length).fill('')]
  return (count) => lastRows((y) => all[y], 0, all.length, count)
}

describe('the rows Chat reads from the terminal', () => {
  it('finds what stands at the top of a screen taller than what is read', () => {
    const words = ['Claude Code', '', '❯ Try "fix lint errors"', '  ⏵⏵ bypass permissions on']
    expect(screen(words, 112)(80)).toEqual(words)
    expect(screen(words, 30)(80)).toEqual(words)
  })

  it('gives the newest rows of a long talk', () => {
    const talk = Array.from({ length: 300 }, (_, n) => `line ${n}`)
    expect(screen(talk, 300)(3)).toEqual(['line 297', 'line 298', 'line 299'])
  })

  it('stays empty rows while nothing is drawn, so nothing is sent too early', () => {
    expect(screen([], 112)(80)).toEqual(Array(80).fill(''))
  })

  it('never tells the words an earlier session left above an empty screen', () => {
    const all = ['Bye.', '❯ No, exit', '  Yes, I accept', ...Array(40).fill('')]
    const read = (count) => lastRows((y) => all[y], 3, all.length, count)
    expect(read(80)).toEqual(Array(40).fill(''))
    all[3] = 'Claude Code'
    expect(read(80)).toEqual(['Bye.', '❯ No, exit', '  Yes, I accept', 'Claude Code'])
  })

  it('is what the panel reads the screen with', () => {
    expect(readFileSync(new URL('./TerminalPanel.vue', import.meta.url), 'utf8')).toMatch(/return lastRows\(/)
  })
})
