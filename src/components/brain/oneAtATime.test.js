import { describe, expect, it } from 'vitest'
import { oneAtATime } from './oneAtATime.js'

describe('one press at a time', () => {
  it('holds a second press of its own kind, never one of another', async () => {
    const said = []
    const talk = oneAtATime((words) => said.push(words))
    const media = oneAtATime((words) => said.push(words))
    let made
    const voice = media.run('voice', () => new Promise((done) => (made = done)))
    expect(media.now.value).toBe('voice')
    // a line is sent while the last reply's voice is still made
    expect(await talk.run('answer', async () => {})).toBe(true)
    expect(await media.run('picture', async () => {})).toBe(false)
    made()
    expect(await voice).toBe(true)
    expect(media.now.value).toBe('')
  })

  it('says why it failed, and is free again', async () => {
    let said = 'old'
    const { now, run } = oneAtATime((words) => (said = words))
    expect(await run('clear', async () => { throw 'Wait for the reply first.' })).toBe(false)
    expect([said, now.value]).toEqual(['Wait for the reply first.', ''])
    expect(await run('clear', async () => {})).toBe(true)
    expect(said).toBe('')
  })
})
