import { describe, expect, it } from 'vitest'
import { ROOMS_OUT, canMoveOut, moveButton, outAfter } from './roomwindow.js'

describe('a room in a window of its own', () => {
  it('lets only the listed rooms move out', () => {
    expect(ROOMS_OUT).toEqual(['chat', 'dev', 'story', 'studio'])
    expect(canMoveOut('dev')).toBe(true)
    for (const stays of ['home', 'browser', 'launcher', '', undefined, 'DEV']) expect(canMoveOut(stays)).toBe(false)
  })

  // These end their session, or lose a picture or a song kept only in the page, when they are taken
  // down: moving them out would stop or lose the member's work.
  it('keeps the rooms that end their work when taken down in Castle', () => {
    for (const stays of ['worldsmith', 'scriptorium', 'music', 'photo']) expect(canMoveOut(stays)).toBe(false)
  })

  it('keeps the list of rooms that are out', () => {
    expect(outAfter([], { room: 'dev', out: true })).toEqual(['dev'])
    expect(outAfter(['studio'], { room: 'chat', out: true })).toEqual(['chat', 'studio'])
    expect(outAfter(['chat', 'dev'], { room: 'dev', out: true })).toEqual(['chat', 'dev'])
    expect(outAfter(['chat', 'dev'], { room: 'chat', out: false })).toEqual(['dev'])
    expect(outAfter(['dev'], { room: 'chat', out: false })).toEqual(['dev'])
    // a room that stays in Castle, or no event at all, changes nothing
    expect(outAfter(['dev'], { room: 'home', out: true })).toEqual(['dev'])
    expect(outAfter(['dev', 'home'], null)).toEqual(['dev'])
    expect(outAfter(null, undefined)).toEqual([])
  })

  it('words the top bar button by where the room is', () => {
    expect(moveButton('home', [])).toBe(null)
    expect(moveButton('dev', [], 'DEV')).toEqual({ out: false, title: 'Open DEV in a window of its own' })
    expect(moveButton('dev', ['dev'], 'DEV')).toEqual({ out: true, title: 'Bring DEV back into Castle' })
    expect(moveButton('studio', null).title).toBe('Open STUDIO in a window of its own')
  })
})
