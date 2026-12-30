import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { answerLine, dreamedWords, kindWord, pressesOf, proofWords, shownChange, sidesOf, splitChanges, waitingWords } from './dreams.js'

const change = (id, state, more = {}) => ({ id, state, kind: 'drop', target: 'Today', ...more })

describe('DREAMS', () => {
  it('keeps the waiting changes apart from the answered ones', () => {
    const s = splitChanges([change(3, 'proposed'), change(2, 'accepted'), change(1, 'dismissed')])
    expect(s.waiting.map((c) => c.id)).toEqual([3])
    expect(s.decided.map((c) => c.id)).toEqual([2, 1])
    expect(splitChanges(null)).toEqual({ waiting: [], decided: [] })
  })

  it('shows the picked change also once it is answered, else the first that waits', () => {
    const all = [change(3, 'proposed'), change(2, 'accepted')]
    expect(shownChange(all, 2).id).toBe(2)
    expect(shownChange(all, 0).id).toBe(3)
    expect(shownChange([change(2, 'undone')], 0)).toBeNull()
    expect(shownChange(null, 1)).toBeNull()
  })

  it('offers Accept and No while a change waits, Undo only once accepted, nothing after No', () => {
    expect(pressesOf(change(1, 'proposed'))).toEqual(['accept', 'dismiss'])
    expect(pressesOf(change(1, 'accepted'))).toEqual(['undo'])
    expect(pressesOf(change(1, 'dismissed'))).toEqual([])
    expect(pressesOf(change(1, 'undone'))).toEqual([])
    expect(pressesOf(null)).toEqual([])
  })

  it('says how many wait, and nothing before it is known', () => {
    expect([null, 0, 1, 3].map(waitingWords)).toEqual(['', 'Nothing waits for you', '1 waits for you', '3 wait for you'])
  })

  it('names the proof and the answer in plain words', () => {
    expect(proofWords('diary:2026-11-30')).toBe('The diary of November 30, 2026')
    expect(proofWords('section: Open threads')).toBe('The session memory itself, under "Open threads"')
    expect(answerLine(change(1, 'proposed'))).toBe('')
    expect(answerLine(change(1, 'dismissed', { decidedAt: '2026-12-30 09:00' }))).toBe('You said No to this (2026-12-30 09:00). The memory stayed as it was.')
    expect(answerLine(change(1, 'accepted'))).toBe('You accepted this. Undo puts the old words back.')
  })

  it('marks only the lines that leave and the ones that come', () => {
    const s = sidesOf({ was: '- a\n- b\n\n- b', becomes: '- a\n- b\n- c' })
    expect(s.was.filter((l) => l.moves).map((l) => l.text)).toEqual(['- b'])
    expect(s.becomes.filter((l) => l.moves).map((l) => l.text)).toEqual(['- c'])
    expect(sidesOf({ was: '- a', becomes: '' })).toEqual({ was: [{ text: '- a', moves: true }], becomes: [] })
    expect(sidesOf(null)).toEqual({ was: [], becomes: [] })
  })

  it('knows the four kinds', () => {
    expect(['replace', 'drop', 'merge', 'add', 'odd'].map(kindWord)).toEqual(['replace', 'drop', 'merge', 'add', 'change'])
  })

  it('says what a dream came to', () => {
    expect(dreamedWords(['DREAM nothing to tidy this time'])).toBe('Nothing new to tidy this time.')
    expect(dreamedWords(['DREAM proposed #1 drop "Today" - waiting', 'DREAM proposed #2 add "Work" - waiting', 'DREAM refused "Old": no'])).toBe("2 new changes wait for you. 1 was left out because Castle's checks did not pass.")
  })

  it("takes every colour from the theme's variables", () => {
    for (const file of ['./DreamsPage.vue', '../widgets/DreamsWidget.vue']) {
      const style = readFileSync(new URL(file, import.meta.url), 'utf8').split('<style')[1]
      expect(style).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(/i)
    }
  })
})
