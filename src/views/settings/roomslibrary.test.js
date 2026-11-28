import { describe, expect, it } from 'vitest'
import { CORE_ROOMS, badgeOf, canRemove, entriesFor, isNewer, libraryEntries, needWords, removeWarnings, sizeWords } from './roomslibrary.js'

const pack = (id, extra = {}) => ({ id, name: id.toUpperCase(), version: '1.0.0', maker: 'Kiyo', room: { label: id.toUpperCase() }, ok: true, sealed: false, holdsData: false, needs: [], uses: [], size: 0, ...extra })

describe('the rooms library', () => {
  it('lists the core, then Castle\'s own rooms with their switch, then the packs', () => {
    const entries = libraryEntries([{ id: 'photo', label: 'PHOTO' }, { id: 'diary', label: 'DIARY' }], [pack('calendar')], { diary: false })
    expect(entries.map((e) => e.key)).toEqual([...CORE_ROOMS.map((r) => `core:${r.id}`), 'room:photo', 'room:diary', 'pack:calendar'])
    expect(entries.find((e) => e.id === 'photo').shown).toBe(true)
    expect(entries.find((e) => e.id === 'diary').shown).toBe(false)
    expect(entries[0].shown).toBe(null) // the core has no switch
  })

  it('says what each room is, and only a pack without your data comes off', () => {
    const [core] = libraryEntries([], [], {})
    expect(badgeOf(core)).toEqual({ text: 'Part of Castle', tone: 'core' })
    expect(canRemove(core)).toBe(false)
    const entry = (p) => libraryEntries([], [p], {}).at(-1)
    expect(badgeOf(entry(pack('finance', { holdsData: true, sealed: true })))).toEqual({ text: 'Locked - holds your data', tone: 'locked' })
    expect(canRemove(entry(pack('finance', { holdsData: true })))).toBe(false)
    expect(badgeOf(entry(pack('calendar', { sealed: true }))).text).toBe('Sealed by Kiyo')
    expect(badgeOf(entry(pack('odd', { ok: false }))).text).toBe('Needs attention')
    expect(canRemove(entry(pack('calendar')))).toBe(true)
  })

  it('says what a pack needs and what removing one means for the others', () => {
    expect([needWords({ key: 'suno' }), needWords({ technology: 'calendar' }), needWords({ castle: '0.9.0' }), needWords({})]).toEqual(['Your Suno key', 'Technology: calendar', 'Castle 0.9.0', ''])
    expect(removeWarnings({ need: ['COMIC'], uses: ['STORY'] }, 'ART')).toEqual([
      'COMIC needs ART. COMIC will stop opening until ART is back.',
      'STORY uses ART. It keeps working, with less.',
    ])
    expect(removeWarnings(null, 'ART')).toEqual([])
  })

  it('names sizes, and fills Available and Updates from the rooms Castle carries', () => {
    expect([sizeWords(0), sizeWords(300), sizeWords(2_200_000)]).toEqual(['', '1 KB', '2.1 MB'])
    const entries = libraryEntries([], [], {})
    expect(entriesFor('installed', entries)).toBe(entries)
    expect(entriesFor('available', entries)).toEqual([])
    const carried = [
      { id: 'calendar', name: 'Calendar', version: '1.0.0', room: { label: 'CALENDAR' }, sealed: true, installed: null, needs: [], uses: [] },
      { id: 'finance', name: 'Finance', version: '1.2.0', room: { label: 'FINANCE' }, sealed: true, installed: '1.1.9', needs: [], uses: [] },
      { id: 'photo', name: 'Photo', version: '1.0.0', room: { label: 'PHOTO' }, sealed: false, installed: '1.0.0', needs: [], uses: [] },
    ]
    expect(entriesFor('available', entries, carried).map((e) => e.id)).toEqual(['calendar'])
    const updates = entriesFor('updates', entries, carried)
    expect(updates.map((e) => [e.id, e.update])).toEqual([['finance', true]])
    expect(badgeOf(updates[0]).text).toBe('Sealed by Kiyo')
    expect([isNewer('1.2.0', '1.1.9'), isNewer('1.10.0', '1.9.9'), isNewer('1.0.0', '1.0.0'), isNewer('0.9.0', '1.0.0')]).toEqual([true, true, false, false])
  })
})
