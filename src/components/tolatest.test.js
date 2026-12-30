import { readFileSync } from 'node:fs'
import { parse } from '@vue/compiler-sfc'
import { describe, expect, it } from 'vitest'
import { logScroll } from './logscroll.js'

const START = { away: false, unseen: false, base: 0 }
const walk = (...steps) => steps.reduce((state, [viewportY, baseY]) => logScroll(state, { viewportY, baseY }), START)

describe('the arrow in the Log', () => {
  it('stays hidden while the newest line shows, also as lines arrive', () => {
    expect(walk([0, 0], [40, 40], [90, 90])).toMatchObject({ away: false, unseen: false })
    expect(walk([89, 90])).toMatchObject({ away: false })
  })
  it('shows once the member scrolls up, without a dot', () => {
    expect(walk([90, 90], [50, 90])).toMatchObject({ away: true, unseen: false })
  })
  it('gets a dot when lines arrive meanwhile, and keeps it while the member goes on reading', () => {
    expect(walk([90, 90], [50, 90], [50, 95])).toMatchObject({ away: true, unseen: true })
    expect(walk([90, 90], [50, 90], [50, 95], [20, 95])).toMatchObject({ away: true, unseen: true })
  })
  it('goes away with its dot at the newest line, and after the screen is cleared', () => {
    expect(walk([90, 90], [50, 90], [50, 95], [95, 95])).toMatchObject({ away: false, unseen: false })
    expect(walk([90, 90], [50, 90], [50, 95], [0, 0])).toMatchObject({ away: false, unseen: false })
  })
})

describe('the arrow in Chat', () => {
  const source = readFileSync(new URL('./ChatEntries.vue', import.meta.url), 'utf8')
  const elements = (node) => node.children.filter((n) => n.type === 1)
  it('sits beside the scroller, not inside it, where it would scroll away with the messages', () => {
    const [feed, ...rest] = elements(parse(source).descriptor.template.ast)
    expect(rest).toEqual([])
    const [scroller, arrow] = elements(feed)
    expect(scroller.props.some((p) => p.name === 'ref' && p.value?.content === 'scroller')).toBe(true)
    expect(arrow.tag).toBe('ToLatestButton')
  })
})
