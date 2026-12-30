import { describe, expect, it } from 'vitest'
import { moveTab, neighbourOf, orderTabs, wheelShift } from './taborder.js'

const TABS = ['home', 'theme', 'apps', 'chat', 'dev'].map((id) => ({ id, label: id.toUpperCase() }))
const ids = (tabs) => tabs.map((t) => t.id)

describe('the top bar in the member order', () => {
  it('keeps Castle order when nothing is saved', () => {
    expect(ids(orderTabs(TABS, []))).toEqual(['home', 'theme', 'apps', 'chat', 'dev'])
    expect(ids(orderTabs(TABS, undefined))).toEqual(['home', 'theme', 'apps', 'chat', 'dev'])
  })
  it('follows the saved order, puts tabs it does not name after their Castle neighbour, and passes over old ids', () => {
    expect(ids(orderTabs(TABS, ['dev', 'gone', 'home']))).toEqual(['dev', 'home', 'theme', 'apps', 'chat'])
  })
  it('lands a room from a later release beside the tab Castle puts it after', () => {
    const later = ['home', 'widgets', 'theme', 'apps', 'myprofile', 'chat', 'dev'].map((id) => ({ id, label: id.toUpperCase() }))
    expect(ids(orderTabs(later, ['dev', 'home', 'apps', 'theme', 'chat']))).toEqual(['dev', 'home', 'widgets', 'apps', 'myprofile', 'theme', 'chat'])
    expect(ids(orderTabs([{ id: 'first' }, ...TABS], ['dev', 'home']))).toEqual(['first', 'dev', 'home', 'theme', 'apps', 'chat'])
  })
})

describe('moving a tab', () => {
  const all = ['home', 'theme', 'apps', 'chat', 'dev']
  it('drops it after the tab it lands on when moving right, before it when moving left', () => {
    expect(moveTab(all, 'home', 'apps')).toEqual(['theme', 'apps', 'home', 'chat', 'dev'])
    expect(moveTab(all, 'dev', 'theme')).toEqual(['home', 'dev', 'theme', 'apps', 'chat'])
    expect(moveTab(all, 'dev', 'home')).toEqual(['dev', 'home', 'theme', 'apps', 'chat'])
  })
  it('gives the same list back when nothing moves', () => {
    expect(moveTab(all, 'chat', 'chat')).toBe(all)
    expect(moveTab(all, 'nope', 'chat')).toBe(all)
    expect(all).toEqual(['home', 'theme', 'apps', 'chat', 'dev'])
  })
  it('finds the visible neighbour for the keyboard, and none at the ends', () => {
    expect(neighbourOf(['home', 'chat', 'dev'], 'chat', -1)).toBe('home')
    expect(neighbourOf(['home', 'chat', 'dev'], 'chat', 1)).toBe('dev')
    expect(neighbourOf(['home', 'chat', 'dev'], 'dev', 1)).toBeNull()
    expect(neighbourOf(['home', 'chat', 'dev'], 'gone', 1)).toBeNull()
  })
})

describe('the mouse wheel over the tabs', () => {
  const wide = { scrollWidth: 1500, clientWidth: 900 }
  const wheel = (deltaY, deltaX = 0, ctrlKey = false) => ({ deltaX, deltaY, ctrlKey })
  it('moves tabs that do not all fit, both ways', () => {
    expect(wheelShift(wheel(100), wide)).toBe(100)
    expect(wheelShift(wheel(-100), wide)).toBe(-100)
  })
  it('leaves the wheel alone when every tab fits', () => {
    expect(wheelShift(wheel(100), { scrollWidth: 900, clientWidth: 900 })).toBe(0)
  })
  it('leaves a sideways wheel or trackpad, and Ctrl with the wheel, to the window', () => {
    expect(wheelShift(wheel(5, 80), wide)).toBe(0)
    expect(wheelShift(wheel(0, 80), wide)).toBe(0)
    expect(wheelShift(wheel(100, 0, true), wide)).toBe(0)
  })
})
