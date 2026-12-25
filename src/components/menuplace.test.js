import { describe, expect, it } from 'vitest'
import { insideWindow } from './menuplace.js'

describe('a menu opened at the pointer', () => {
  const page = { innerWidth: 1000, innerHeight: 600 }
  const menu = { offsetWidth: 200, offsetHeight: 100 }

  it('stays at the pointer when it fits, and comes back inside when it does not', () => {
    expect(insideWindow({ x: 300, y: 200 }, menu, page)).toEqual({ x: 300, y: 200 })
    expect(insideWindow({ x: 990, y: 590 }, menu, page)).toEqual({ x: 796, y: 496 })
  })

  it('never starts past the left or the top, however small the window', () => {
    expect(insideWindow({ x: 50, y: 50 }, menu, { innerWidth: 150, innerHeight: 80 })).toEqual({ x: 4, y: 4 })
  })
})
