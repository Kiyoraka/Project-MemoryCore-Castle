import { afterEach, describe, expect, it, vi } from 'vitest'
import { pageStats, startHeartbeat } from './heartbeat.js'

describe('startHeartbeat', () => {
  afterEach(() => vi.useRealTimers())

  it('beats at once, then every interval, with the tab in front, until stopped', () => {
    vi.useFakeTimers()
    const sent = []
    let tab = 'home'
    const stop = startHeartbeat(() => tab, 2000, (t) => sent.push(t), () => null)
    expect(sent).toEqual(['home'])
    tab = 'gate'
    vi.advanceTimersByTime(4000)
    expect(sent).toEqual(['home', 'gate', 'gate'])
    stop()
    vi.advanceTimersByTime(4000)
    expect(sent.length).toBe(3)
  })

  it('never throws when Castle cannot be told', () => {
    vi.useFakeTimers()
    const stop = startHeartbeat(
      () => 'home',
      2000,
      () => {
        throw new Error('no Keep')
      },
      () => null,
    )
    expect(() => vi.advanceTimersByTime(2000)).not.toThrow()
    stop()
  })

  it('still beats when the numbers cannot be read', () => {
    vi.useFakeTimers()
    const sent = []
    const stop = startHeartbeat(
      () => 'gate',
      2000,
      (t, stats) => sent.push([t, stats]),
      () => {
        throw new Error('no document')
      },
    )
    expect(sent).toEqual([['gate', null]])
    stop()
  })
})

describe('pageStats', () => {
  it('counts script memory, elements, pictures and data-URL text', () => {
    const MB = 1024 * 1024
    const data = 'data:image/png;base64,' + 'A'.repeat(MB - 22)
    const doc = {
      getElementsByTagName: () => ({ length: 1200 }),
      images: [{ currentSrc: data }, { src: 'asset://x.png' }, { src: data }],
    }
    const perf = { memory: { usedJSHeapSize: 300 * MB, jsHeapSizeLimit: 4096 * MB } }
    expect(pageStats(doc, perf)).toEqual({
      jsHeapMb: 300,
      jsHeapLimitMb: 4096,
      domNodes: 1200,
      images: 3,
      dataUrlMb: 4,
      dataUrlBy: [{ by: 'outside the screens', mb: 4 }],
    })
  })

  it('names the screens that hold the data URLs, heaviest first (S-1221-4)', () => {
    const MB = 1024 * 1024
    const big = 'data:image/png;base64,' + 'A'.repeat(MB)
    const small = 'data:image/png;base64,' + 'A'.repeat(MB / 4)
    const under = (cls) => ({ closest: () => ({ classList: [cls], tagName: 'SECTION' }) })
    const doc = {
      getElementsByTagName: () => ({ length: 10 }),
      images: [
        { src: big, ...under('chat-room') },
        { src: big, ...under('chat-room') },
        { src: small, ...under('library') },
        { src: 'asset://a.png', ...under('home') },
      ],
    }
    const stats = pageStats(doc, {})
    expect(stats.dataUrlBy.map((o) => o.by)).toEqual(['chat-room', 'library'])
    expect(stats.dataUrlBy[0].mb).toBeGreaterThan(stats.dataUrlBy[1].mb)
    // no data URLs: no owners line
    expect(pageStats({ getElementsByTagName: () => ({ length: 1 }), images: [{ src: 'asset://a.png' }] }, {}).dataUrlBy).toBeUndefined()
  })

  it('leaves out what the page cannot say', () => {
    expect(pageStats(null, {})).toEqual({})
  })
})
