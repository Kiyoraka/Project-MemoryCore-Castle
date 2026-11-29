import { describe, expect, it } from 'vitest'
import { WIDGETS } from '../../../components/widgets/widgetplaces.js'
import { CENTRE_SHARE, DESIGN_H, DESIGN_W, NARROW_W, frameOf, toScreen, FLEX, GAP, MARGIN, cardOf, fitScale, scaleQuad, distribute, edges, homography, layout, pagesOf, patch, quad, share, view } from './layout.js'

const v = view(1440, 852)
const L = layout(v)
const q = (k) => quad(v, patch(v, L[k]))

// apply a CSS matrix3d (column-major) to a point of the flat widget
function apply(m, x, y) {
  const n = m.slice(9, -1).split(',').map(Number)
  const X = n[0] * x + n[4] * y + n[12]
  const Y = n[1] * x + n[5] * y + n[13]
  const W = n[3] * x + n[7] * y + n[15]
  return [X / W, Y / W]
}

describe('the cockpit layout', () => {
  it('has a card for every Castle widget', () => {
    for (const w of WIDGETS) expect(cardOf(w.id), w.id).not.toBe(null)
  })

  it('keeps the outer cards MARGIN px from the edges of HOME', () => {
    expect(q('LOUT')[0][0]).toBeCloseTo(MARGIN, 0)
    expect(q('ROUT')[1][0]).toBeCloseTo(1440 - MARGIN, 0)
    expect(q('LOUT')[0][1]).toBeCloseTo(MARGIN, 0)
    expect(q('LBOT')[3][1]).toBeCloseTo(852 - MARGIN, 0)
  })

  it('is mirrored left and right', () => {
    for (const [l, r] of [['LOUT', 'ROUT'], ['LBOT', 'RBOT'], ['LIN', 'RIN']]) {
      expect(q(l)[0][0]).toBeCloseTo(1440 - q(r)[1][0], 3)
      expect(q(l)[0][1]).toBeCloseTo(q(r)[1][1], 3)
    }
  })

  it('leaves GAP px between the rows, measured at the middle of the column (the outer edge looks bigger)', () => {
    const mid = (k, edge) => edges(v, patch(v, L[k]))[edge][12][1]
    expect(mid('LCOL', 'top') - mid('LOUT', 'bottom')).toBeCloseTo(GAP, 0)
    expect(mid('LBOT', 'top') - mid('LCOL', 'bottom')).toBeCloseTo(GAP, 0)
  })

  it('bends a flat widget exactly onto its card corners', () => {
    const corners = q('LOUT')
    const m = homography(300, 200, corners)
    const flat = [[0, 0], [300, 0], [300, 200], [0, 200]]
    flat.forEach(([x, y], i) => {
      const [X, Y] = apply(m, x, y)
      expect(X).toBeCloseTo(corners[i][0], 3)
      expect(Y).toBeCloseTo(corners[i][1], 3)
    })
  })

  it('stacks two widgets on one page without overlap, above the page buttons', () => {
    const a = share(L.LCOL, v, 0, 2, true)
    const b = share(L.LCOL, v, 1, 2, true)
    expect(a.e[1]).toBeCloseTo(L.LCOL.e[1])
    expect(b.e[1]).toBeLessThan(a.e[0])
    expect(b.e[0]).toBeGreaterThan(L.LCOL.e[0])
  })
})

describe('the MFD pages', () => {
  it('shows only switched-on widgets, each on its own card', () => {
    const a = distribute(['today', 'usage', 'disks'])
    expect(a.LOUT).toEqual(['today'])
    expect(a.RIN).toEqual(['usage'])
    expect(a.ROUT).toEqual(['disks'])
  })

  it('lets an empty card borrow from the fullest card, the same side first', () => {
    const a = distribute(['today', 'calendar', 'automations', 'projects', 'diary', 'usage', 'disks'])
    expect(a.LCOL.length).toBe(1)
    expect(FLEX.LCOL.side).toBe('L')
    const all = Object.values(a).flat()
    expect(new Set(all).size).toBe(all.length)
  })

  it('works with every widget on', () => {
    const a = distribute(WIDGETS.map((w) => w.id))
    expect(a.LCOL).toEqual(['sentinel', 'growth', 'backup', 'database'])
    expect(pagesOf(a.LCOL, 2)).toEqual([['sentinel', 'growth'], ['backup', 'database']])
  })

  it('keeps cards empty (powered down) when nothing is left to borrow', () => {
    const a = distribute(['today'])
    expect(a.LOUT).toEqual(['today'])
    expect(a.RIN).toEqual([])
  })
})

describe('a small window', () => {
  it('keeps the design size at or above it and shrinks below it, by the tighter side', () => {
    expect(fitScale(1440, 900)).toBe(1)
    expect(fitScale(DESIGN_W, DESIGN_H)).toBe(1)
    expect(fitScale(960, 900)).toBeCloseTo(0.75)
    expect(fitScale(1440, 380)).toBeCloseTo(0.5)
    expect(fitScale(0, 900)).toBe(1)
  })
  it('shrinks a quad toward the top-left corner and leaves it alone at 1', () => {
    const q = [[10, 20], [110, 20], [110, 70], [10, 70]]
    expect(scaleQuad(q, 1)).toBe(q)
    expect(scaleQuad(q, 0.5)).toEqual([[5, 10], [55, 10], [55, 35], [5, 35]])
  })
})

describe('a narrow window', () => {
  it('is the full cockpit from NARROW_W up', () => {
    const f = frameOf(1440, 852)
    expect(f).toMatchObject({ narrow: false, k: 1, off: 0 })
    expect(f.v.w).toBe(1440)
    expect(frameOf(NARROW_W, 760).narrow).toBe(false)
  })
  it('lays the middle out on a wider view and shows its middle, at the design size at least', () => {
    const f = frameOf(960, 672)
    expect(f.narrow).toBe(true)
    expect(f.off).toBeCloseTo((960 / CENTRE_SHARE - 960) / 2)
    expect(f.v.w * f.k).toBeCloseTo(960 / CENTRE_SHARE)
    expect(f.k).toBeCloseTo(672 / DESIGN_H)
  })
  it('keeps the middle cards inside the window', () => {
    for (const [w, h] of [[1100, 712], [960, 672], [720, 852], [800, 552]]) {
      const f = frameOf(w, h)
      const L = layout(f.v)
      const left = toScreen(quad(f.v, patch(f.v, L.LIN)), f)
      const right = toScreen(quad(f.v, patch(f.v, L.RIN)), f)
      expect(Math.min(left[0][0], left[3][0])).toBeGreaterThan(20)
      expect(Math.max(right[1][0], right[2][0])).toBeLessThan(w - 20)
    }
  })
})
