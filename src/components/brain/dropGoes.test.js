import { describe, expect, it } from 'vitest'
import { dropGoes } from './dropGoes.js'

describe('a file dropped on HOME', () => {
  it('goes to what is on show, never to the chat behind a brain', () => {
    expect(dropGoes({ brain: false, view: 'chat' })).toBe('chat')
    expect(dropGoes({ brain: true, view: 'chat' })).toBe('brain')
    expect(dropGoes({ brain: false, view: 'log' })).toBe('log')
    expect(dropGoes({ brain: true, view: 'log', terminal: true })).toBe('log')
    expect(dropGoes({ brain: true, view: 'log', terminal: false })).toBe('')
    expect(dropGoes({ brain: true, view: 'profile' })).toBe('')
  })
})
