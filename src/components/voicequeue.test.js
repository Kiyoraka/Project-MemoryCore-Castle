import { describe, expect, it } from 'vitest'
import { createVoiceQueue, gapAfter, newVoices } from './voicequeue.js'

describe('her voice lines, one after another', () => {
  it('a voice that lands while another plays waits, then plays when the first ends', () => {
    const q = createVoiceQueue()
    expect(q.arrive('a.mp3', false)).toBe('a.mp3')
    expect(q.arrive('b.mp3', true)).toBe(null)
    expect(q.arrive('b.mp3', true)).toBe(null)
    expect(q.waiting).toEqual(['b.mp3'])
    expect(q.ended()).toBe('b.mp3')
    expect(q.ended()).toBe(null)
  })

  it('his click plays at once and clears the line', () => {
    const q = createVoiceQueue()
    q.arrive('a.mp3', false)
    q.arrive('b.mp3', true)
    expect(q.choose('old.mp3')).toBe('old.mp3')
    expect(q.waiting).toEqual([])
    q.stop()
    expect(q.ended()).toBe(null)
  })
})

describe('every voice line of one reply', () => {
  const voice = (n) => ({ id: `v${n}`, role: 'voice', path: `${n}.mp3` })

  it('hears them all in order, even when they land in one read', () => {
    const q = createVoiceQueue()
    const now = newVoices([], [voice(1), { id: 't', role: 'companion' }, voice(2), voice(3)]).map((v) => q.arrive(v, false))
    expect(now.map((v) => v?.id ?? null)).toEqual(['v1', null, null])
    expect([q.ended().id, q.ended().id, q.ended()]).toEqual(['v2', 'v3', null])
  })

  it('never plays a line the chat already holds, nor the same one twice', () => {
    expect(newVoices([voice(1)], [voice(1), voice(2), voice(2)]).map((v) => v.id)).toEqual(['v2'])
  })

  it('breathes as the line ended', () => {
    const mid = () => 0.5
    expect([gapAfter('Hey!', mid), gapAfter('I am here.', mid), gapAfter('Can you hear me?', mid), gapAfter('Well…', mid), gapAfter(undefined, mid)]).toEqual([600, 800, 1000, 1500, 800])
  })
})
