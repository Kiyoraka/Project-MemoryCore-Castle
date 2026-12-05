import { describe, expect, it } from 'vitest'
import { DEFAULT_THEME_ID, SKINS, builtInThemes, keepForEdition, orbsOf, skinClass } from './loader.js'

describe('a theme\'s widget skin', () => {
  it('gives HOME the class of a skin Castle knows, and nothing for any other name', () => {
    expect(skinClass({ widgetSkin: 'carved-wood' })).toBe('skin-carved-wood')
    expect(skinClass({ widgetSkin: 'neon-tiger' })).toBe('')
    expect(skinClass({})).toBe('')
    expect(skinClass(null)).toBe('')
  })

  it('names only skins Castle knows in the built-in themes, and none for The Constellation', () => {
    const themes = builtInThemes()
    for (const t of themes) if (t.widgetSkin) expect(SKINS).toContain(t.widgetSkin)
    expect(themes.find((t) => t.id === 'constellation')?.widgetSkin).toBeUndefined()
  })

  it('brings the three places of Nov 20 with their own skins and wallpapers, and no video yet', () => {
    const themes = builtInThemes()
    const expected = { 'windmill-hill': 'windmill-cloud', 'thousand-sails': 'lighthouse-beam', 'lantern-falls': 'still-water' }
    for (const [id, skin] of Object.entries(expected)) {
      const theme = themes.find((t) => t.id === id)
      expect(theme?.name).toMatch(/^The /)
      expect(theme.widgetSkin).toBe(skin)
      expect(skinClass(theme)).toBe(`skin-${skin}`)
      expect(theme.wallpaperUrl).toBeTruthy()
      expect(theme.motionVideoUrl).toBeNull()
    }
  })
})

describe('the added built-in choices', () => {
  it('discovers the three new themes with valid walls, skins and borrowed pictures', () => {
    const themes = builtInThemes()
    const expected = {
      'ember-archive': { skin: 'carved-wood', wallpaperFrom: 'sunset-shore' },
      'verdant-signal': { skin: 'bioluminescent', wallpaperFrom: 'green-river' },
      'violet-frequency': { skin: 'ripple-glass', wallpaperFrom: 'star-shore' },
    }
    for (const [id, want] of Object.entries(expected)) {
      const theme = themes.find((t) => t.id === id)
      expect(theme?.name).toMatch(/^The /)
      expect(theme.wallpaperFrom).toBe(want.wallpaperFrom)
      expect(theme.wallpaperUrl).toBeTruthy()
      expect(theme.widgetSkin).toBe(want.skin)
      expect(skinClass(theme)).toBe(`skin-${want.skin}`)
      expect(theme.motion?.kind).toBe('twinkle')
    }
  })

  it('names and describes what their borrowed pictures show, never a library, a grove or a city', () => {
    const themes = builtInThemes()
    const expected = {
      'ember-archive': { name: 'The Ember Tide', shows: /sunset beach/ },
      'verdant-signal': { name: 'The Firefly River', shows: /emerald river/ },
      'violet-frequency': { name: 'The Violet Surf', shows: /night beach/ },
    }
    for (const [id, want] of Object.entries(expected)) {
      const theme = themes.find((t) => t.id === id)
      expect(theme.name).toBe(want.name)
      expect(theme.description).toMatch(want.shows)
      for (const text of [theme.name, theme.description]) {
        expect(text).not.toMatch(/library|archive|shelves|pages|lamplit|grove|city|neon|signal|frequency|wavelength/i)
      }
    }
    // every built-in theme keeps a name of its own
    const names = themes.map((t) => t.name)
    expect(new Set(names).size).toBe(names.length)
  })
})

describe('living wallpapers', () => {
  it('gives the two shores and the river their looping videos and leaves the drawn motion to The Constellation alone', () => {
    const themes = builtInThemes()
    const byId = (id) => themes.find((t) => t.id === id)
    for (const id of ['star-shore', 'green-river', 'sunset-shore']) {
      expect(byId(id).motionVideoUrl).toBeTruthy()
      expect(byId(id).motionSoundUrl).toBeTruthy()
      expect(byId(id).motion).toBeUndefined()
    }
    expect(byId('constellation').motionSoundUrl).toBeNull()
    expect(byId('constellation').motion?.kind).toBe('twinkle')
    expect(byId('constellation').motionVideoUrl).toBeNull()
  })
})

describe("a client edition's themes", () => {
  const list = [{ id: 'constellation' }, { id: 'edition-observatory' }, { id: 'edition-superbike' }]

  it("lists only the edition's own themes when it brings them, else every theme", () => {
    expect(keepForEdition(list, 'edition-observatory').map((t) => t.id)).toEqual(['edition-observatory', 'edition-superbike'])
    expect(keepForEdition([{ id: 'constellation' }], 'edition-observatory').map((t) => t.id)).toEqual(['constellation'])
    expect(keepForEdition(list, '')).toBe(list)
  })

  it('is the public Castle in tests: the constellation and every built-in theme', () => {
    expect(DEFAULT_THEME_ID).toBe('constellation')
    expect(builtInThemes().some((t) => t.id === 'constellation')).toBe(true)
  })

  it("reads a theme's orbs: colours that are colours, pictures by pack and orb", () => {
    const o = orbsOf({ ring: '#c9a24b', glow: 'gold', images: { 'rider-caster.rider': 'rider.png', 'bad key': 'x.png', 'rider-caster.caster': 'missing.png' } }, (f) => (f === 'rider.png' ? '/u/rider.png' : null))
    expect(o).toEqual({ ring: '#c9a24b', glow: null, size: null, images: { 'rider-caster.rider': '/u/rider.png', 'rider-caster.caster': null } })
    expect(orbsOf({ size: 176 }, () => null).size).toBe(176)
    expect(orbsOf({ size: 900 }, () => null).size).toBeNull()
    expect(orbsOf({ size: '176' }, () => null).size).toBeNull()
    expect(orbsOf(undefined, () => null)).toBeNull()
  })
})
