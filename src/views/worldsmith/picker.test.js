import { describe, expect, it } from 'vitest'
import { ONLINE_WORDS, applications, attachArgs, everyRow, needsYes, pickLine, readRows, searchRows, withYes } from './picker.js'

const answer = {
  games: [
    { pid: 10, exe: 'HollowSaga.exe', title: 'Hollow Saga', refused: false, reason: '', warning: '' },
    { pid: 11, exe: 'StarRail.exe', title: 'Star Rail', refused: false, reason: '', warning: 'This game is talking to the internet.' },
    { pid: 12, exe: 'Valorant.exe', title: 'Valorant', refused: true, reason: 'anti-cheat (Riot Vanguard)', warning: 'x' },
    { pid: 13, exe: 'explorer.exe', title: 'File Explorer', refused: false, reason: '', warning: '' },
    { pid: 0, exe: 'bad.exe', title: 'Bad' },
  ],
}

describe('the Attach game picker', () => {
  it('reads the rows with their refusal, warning, memory and remembered yes', () => {
    const rows = readRows(answer, 'games', [{ exe: 'hollowsaga.exe' }], ['STARRAIL.EXE'])
    expect(rows.map((r) => r.pid)).toEqual([10, 11, 12, 13])
    expect(rows[0].remembered).toBe(true)
    expect(rows[1]).toMatchObject({ warning: 'This game is talking to the internet.', saidYes: true })
    expect(rows[2].warning).toBe('') // a refused game is refused, never only warned
  })

  it('lists likely games under Applications and everything under Windows, refused last', () => {
    const rows = readRows(answer)
    expect(applications(rows).map((r) => r.exe)).toEqual(['HollowSaga.exe', 'StarRail.exe'])
    expect(everyRow(rows).at(-1).exe).toBe('Valorant.exe')
    expect(searchRows(rows, 'star').map((r) => r.pid)).toEqual([11])
    expect(searchRows(rows, '')).toHaveLength(4)
  })

  it('passes --online-ok only on the member\'s yes, never for a refused game', () => {
    const rows = readRows(answer)
    expect(attachArgs(rows[0])).toEqual(['10'])
    expect(attachArgs(rows[1])).toBe(null)
    expect(needsYes(rows[1])).toBe(true)
    expect(attachArgs(rows[1], true)).toEqual(['11', '--online-ok'])
    expect(attachArgs({ ...rows[1], saidYes: true })).toEqual(['11', '--online-ok'])
    expect(attachArgs(rows[2], true)).toBe(null)
    expect(needsYes(rows[2])).toBe(false)
  })

  it('remembers and forgets a yes by exe name, once', () => {
    expect(withYes(['a.exe'], 'StarRail.exe', true)).toEqual(['a.exe', 'starrail.exe'])
    expect(withYes(['a.exe', 'starrail.exe'], 'STARRAIL.EXE', true)).toEqual(['a.exe', 'starrail.exe'])
    expect(withYes(['a.exe', 'starrail.exe'], 'StarRail.exe', false)).toEqual(['a.exe'])
  })

  it('reads the companion\'s PICK line from the session, the newest one', () => {
    expect(pickLine('\x1b[1mthinking\x1b[0m\r\nPICK 11 - Star Rail is open and I have its recipes\r\n')).toEqual({ pid: 11, why: 'Star Rail is open and I have its recipes' })
    expect(pickLine('PICK 10 - first\nPICK none - nothing here looks like a game')).toEqual({ pid: null, why: 'nothing here looks like a game' })
    expect(pickLine('no pick yet')).toBe(null)
    expect(ONLINE_WORDS).toMatch(/^This game is talking to the internet\./)
  })
})
