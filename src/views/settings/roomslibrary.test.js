import { describe, expect, it } from 'vitest'
import { CORE_ROOMS, FOCUS_KEEP, additionWords, badgeOf, closedWords, canRemove, confirmedIds, downAction, downloadable, entriesFor, focusRooms, isNewer, isRemovedRoom, libraryEntries, needWords, removalWords, removeWarnings, sizeWords } from './roomslibrary.js'

const pack = (id, extra = {}) => ({ id, name: id.toUpperCase(), version: '1.0.0', maker: 'Kiyo', room: { label: id.toUpperCase() }, ok: true, sealed: false, holdsData: false, needs: [], uses: [], size: 0, ...extra })

describe('the rooms library', () => {
  it('lists the core, then Castle\'s own rooms with their switch, then the packs', () => {
    const entries = libraryEntries([{ id: 'photo', label: 'PHOTO' }, { id: 'diary', label: 'DIARY' }], [pack('calendar')], { diary: false })
    expect(entries.map((e) => e.key)).toEqual([...CORE_ROOMS.map((r) => `core:${r.id}`), 'room:photo', 'room:diary', 'pack:calendar'])
    expect(entries.find((e) => e.id === 'photo').shown).toBe(true)
    expect(entries.find((e) => e.id === 'diary').shown).toBe(false)
    expect(entries[0].shown).toBe(null) // the core has no switch
  })

  it('says plainly when a room is not open for your type', () => {
    expect(closedWords('LORD', false)).toBe('Not open for Lords')
    expect(closedWords('RULER', true)).toBe('Not open for Travellers', "signed out, the Traveller's list counts")
    expect(closedWords('odd', false)).toBe('Not open for your type')
  })

  it('says what each room is, and only a pack without your data comes off', () => {
    const [core] = libraryEntries([], [], {})
    expect(badgeOf(core)).toEqual({ text: 'Part of Castle', tone: 'core' })
    expect(canRemove(core)).toBe(false)
    const entry = (p) => libraryEntries([], [p], {}).at(-1)
    expect(badgeOf(entry(pack('finance', { holdsData: true, sealed: true })))).toEqual({ text: 'Locked - holds your data', tone: 'locked' })
    expect(canRemove(entry(pack('finance', { holdsData: true })))).toBe(false)
    expect(badgeOf(entry(pack('calendar', { sealed: true }))).text).toBe('Sealed by Kiyo')
    // a ruler's approved seal, and a maker's own unsealed test (packs.rs Tier)
    expect(badgeOf(entry(pack('tide', { sealedBy: 'ashranhelmi' })))).toEqual({ text: 'Sealed by ashranhelmi', tone: 'ruler' })
    expect(badgeOf(entry(pack('mine')))).toEqual({ text: 'Unsealed - yours only', tone: 'unsealed' })
    expect(badgeOf(entry(pack('kiyos', { sealedBy: 'kiyo' }))).text).toBe('Sealed by Kiyo')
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
    expect(entriesFor('installed', entries)).toEqual(entries)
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

describe('removing a room that is part of Castle', () => {
  const builtIn = [{ id: 'diary', label: 'DIARY' }, { id: 'dev', label: 'DEV' }, { id: 'market', label: 'MARKET' }, { id: 'projects', label: 'PROJECTS' }]

  it('keeps only HOME and APPS as the house, and any other built-in room can come off', () => {
    expect(CORE_ROOMS.map((r) => r.id)).toEqual(['home', 'launcher'])
    const entries = libraryEntries(builtIn, [], { market: false })
    expect(canRemove(entries.find((e) => e.id === 'diary'))).toBe(true)
    expect(canRemove(entries.find((e) => e.id === 'home'))).toBe(false)
    expect(isRemovedRoom(entries.find((e) => e.id === 'market'))).toBe(true)
  })

  it('moves a removed room from Installed to Available, where it can be added back', () => {
    const entries = libraryEntries(builtIn, [], { market: false })
    expect(entriesFor('installed', entries).some((e) => e.id === 'market')).toBe(false)
    expect(entriesFor('available', entries, []).map((e) => e.id)).toEqual(['market'])
  })

  it('words the popup: what goes too, what keeps working, the downloads and the button', () => {
    const effect = {
      room: 'calendar',
      goes: [{ id: 'habits', pack: true, label: 'Habit Tracker', because: 'calendar' }],
      uses: [{ id: 'automations', pack: false, label: 'AUTOMATIONS', because: 'calendar' }],
      downloads: [{ room: 'calendar', what: 'A helper', bytes: 2_200_000 }],
    }
    const w = removalWords(effect)
    expect(w.title).toBe('Remove CALENDAR?')
    expect(w.goes).toEqual(['Habit Tracker (pack) needs CALENDAR, so it goes too.'])
    expect(w.uses).toEqual(['AUTOMATIONS uses CALENDAR. It keeps working, with less.'])
    expect(w.downloads).toEqual(['A helper, 2.1 MB'])
    expect(w.button).toBe('Remove 2 rooms')
    expect(removalWords({ room: 'diary', goes: [], uses: [], downloads: [] }).button).toBe('Remove DIARY')
    expect(confirmedIds(effect)).toEqual(['habits'])
  })

  it('words adding back, and Focus on development keeps DEV and PROJECTS', () => {
    expect(additionWords({ room: 'calendar', goes: [{ id: 'diary' }] })).toMatchObject({ title: 'Add CALENDAR back?', goes: ['Adding CALENDAR also adds back DIARY.'], button: 'Add 2 rooms back' })
    expect(FOCUS_KEEP).toEqual(['dev', 'projects'])
    expect(focusRooms(builtIn, { market: false })).toEqual(['diary'])
  })
})

describe('rooms from the shelf', () => {
  const shelf = [
    { id: 'calendar', name: 'Calendar', version: '1.0.0', sizeBytes: 120000, room: { label: 'CALENDAR' }, sealed: true, price: { kind: 'free' }, owned: false, state: 'free', waitingFor: [] },
    { id: 'finance', name: 'Finance', version: '1.0.0', room: { label: 'FINANCE' }, sealed: true, price: { kind: 'points', points: 1200 }, owned: false, state: 'available', waitingFor: [] },
    { id: 'story', name: 'Story', version: '1.0.0', room: { label: 'STORY' }, sealed: true, price: { kind: 'points', points: 300 }, owned: false, state: 'locked', waitingFor: ['art'] },
  ]

  it('puts the shelf first and keeps a carried room only when the shelf has none of it', () => {
    const all = downloadable(shelf, [{ id: 'calendar', version: '0.9.0' }, { id: 'photo', version: '1.0.0' }])
    expect(all.map((c) => [c.id, c.source])).toEqual([['calendar', 'shelf'], ['finance', 'shelf'], ['story', 'shelf'], ['photo', 'carried']])
    expect(all[0].size).toBe(120000)
  })

  it('says what each button does: install, research for points, or wait', () => {
    const [calendar, finance, story] = downloadable(shelf)
    expect(downAction(calendar)).toEqual({ act: 'install', label: 'Install', why: '' })
    expect(downAction(finance)).toEqual({ act: 'research', label: 'Research (1,200 points)', why: '' })
    expect(downAction(story)).toEqual({ act: 'none', label: 'Install', why: 'Research art first.' })
    expect(downAction({ ...finance, owned: true }, true)).toEqual({ act: 'install', label: 'Update', why: '' })
    expect(downAction({ ...finance, price: { kind: 'money', usd: '9.99' } }).act).toBe('none')
    expect(downAction({ id: 'photo', source: 'carried' })).toEqual({ act: 'install', label: 'Install', why: '' })
  })
})
