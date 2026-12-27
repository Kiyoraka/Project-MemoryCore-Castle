import { describe, expect, it } from 'vitest'
import { placesWidgets, sceneLoader, scenePlace } from './scenes.js'

const load = () => Promise.resolve({})
const scenes = { './castle-hud/scene/Scene.vue': load }

describe('Settings > Home under a scene theme', () => {
  it('says the widgets are placed by the theme only for a built-in theme whose scene exists', () => {
    const scenes = { './castle-hud/scene/Scene.vue': () => null }
    expect(placesWidgets({ id: 'castle-hud', scene: true, source: 'built-in' }, scenes)).toBe(true)
    expect(placesWidgets({ id: 'castle-hud', scene: true, source: 'yours' }, scenes)).toBe(false)
    expect(placesWidgets({ id: 'constellation', source: 'built-in' }, scenes)).toBe(false)
    expect(placesWidgets(undefined, scenes)).toBe(false)
  })

  it('leaves the widgets to the member when the scene says it does not place them', () => {
    const own = { id: 'castle-hud', scene: true, source: 'built-in', scenePlaces: false }
    expect(placesWidgets(own, scenes)).toBe(false)
    expect(sceneLoader(own, scenes)).not.toBe(null)
  })
})

describe("a theme's own scene", () => {
  it('loads only for a built-in theme that asks for one', () => {
    expect(sceneLoader({ id: 'castle-hud', scene: true, source: 'built-in' }, scenes)).toBe(load)
    expect(sceneLoader({ id: 'castle-hud', source: 'built-in' }, scenes)).toBe(null)
    expect(sceneLoader({ id: 'constellation', source: 'built-in' }, scenes)).toBe(null)
    expect(sceneLoader(null, scenes)).toBe(null)
  })

  it('never runs code from a folder a member dropped in', () => {
    expect(sceneLoader({ id: 'castle-hud', scene: true, source: 'yours' }, scenes)).toBe(null)
  })

  it('is null when the scene file is missing', () => {
    expect(sceneLoader({ id: 'other', scene: true, source: 'built-in' }, scenes)).toBe(null)
  })

  it('leaves widgets in their usual place when no scene places them', () => {
    expect(scenePlace('clock', {}, null)).toBe(null)
    expect(scenePlace('clock', {}, () => null)).toBe(null)
    expect(scenePlace('clock', {}, () => 'left: 0')).toBe(null)
  })

  it('uses the scene place when one is given', () => {
    expect(scenePlace('clock', {}, (id) => ({ left: '10px', id }))).toEqual({ left: '10px', id: 'clock' })
  })

  it('falls back to the usual place when the scene throws', () => {
    expect(scenePlace('clock', {}, () => { throw new Error('boom') })).toBe(null)
  })
})
