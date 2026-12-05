import { describe, expect, it } from 'vitest'
import { CATALOGUE, NEVER, PERMISSION_WORDS, isAsk, makerReport, packAddress, picturesIn, resolveAsk } from './permissions.js'

const ctx = (pictures = [], dropped = []) => ({ pictures: new Set(pictures), dropped: new Set(dropped) })

describe('what a pack may ask for', () => {
  it('opens a door only when the pack listed its permission', () => {
    expect(resolveAsk(['finance'], 'finance.month', { month: '2026-11' })).toEqual({ command: 'finance_month', args: { month: '2026-11' } })
    expect(resolveAsk([], 'finance.month', {}).error).toMatch(/did not ask for "finance"/)
    expect(resolveAsk(['finance'], 'finance.decide', { id: 7, keep: 'yes' })).toEqual({ command: 'finance_decide', args: { id: 7, keep: false, edits: null } })
    expect(resolveAsk(['finance'], 'finance.decide', {}).error).toBe('That ask is not allowed.')
  })

  it('knows no door outside the catalogue - not a terminal, not keys, not settings', () => {
    for (const op of ['terminal.run', 'key_reveal', 'settings.save', 'constructor', '__proto__', 'toString']) {
      expect(resolveAsk(['finance', 'media.open', 'files.drop'], op, {}).error).toMatch(/cannot ask/)
    }
    const doors = Object.values(CATALOGUE).map((e) => e.command).filter(Boolean)
    expect(doors.every((d) => /^(finance_|media_open$|calendar_|pack_library_topics$|pack_companion_search$|pack_store_get$|pack_store_set$)/.test(d))).toBe(true)
    // the two doors of RIDER and CASTER open only for their own permissions, both his seal alone (packs.rs SEALED_PERMISSIONS)
    expect(CATALOGUE['library.topics'].permission).toBe('library.topics')
    expect(CATALOGUE['companion.search'].permission).toBe('companion.search')
    // the calendar's doors open only for the calendar permission, which installs only with his seal (packs.rs SEALED_PERMISSIONS)
    expect(Object.values(CATALOGUE).filter((e) => /^calendar_/.test(e.command ?? '')).every((e) => e.permission === 'calendar')).toBe(true)
  })

  it('opens or shows only pictures Castle handed it, and passes on only files the member dropped', () => {
    const c = ctx(['C:/memory/finance/r1.jpg'], ['C:/Users/me/Downloads/receipt.png'])
    expect(resolveAsk(['media.open'], 'media.open', { path: 'C:/memory/finance/r1.jpg' }, c)).toEqual({ command: 'media_open', args: { path: 'C:/memory/finance/r1.jpg', folder: false } })
    expect(resolveAsk(['media.open'], 'media.open', { path: 'C:/Windows/system32/config' }, c).error).toBe('That ask is not allowed.')
    expect(resolveAsk(['media.open'], 'media.url', { path: 'C:/memory/finance/r1.jpg' }, c)).toEqual({ local: 'url', args: { path: 'C:/memory/finance/r1.jpg' } })
    expect(resolveAsk(['finance'], 'finance.drop', { paths: ['C:/Users/me/Downloads/receipt.png'] }, c).command).toBe('finance_drop')
    expect(resolveAsk(['finance'], 'finance.drop', { paths: ['C:/Users/me/.ssh/id_rsa'] }, c).error).toBe('That ask is not allowed.')
  })

  it('collects the pictures inside an answer', () => {
    const answer = { waiting: [{ id: 1, pictureFile: 'a.jpg' }], kept: [{ id: 2, pictureFile: '' }, { id: 3, nested: { pictureFile: 'b.png' } }] }
    expect([...picturesIn(answer)]).toEqual(['a.jpg', 'b.png'])
  })

  it('reads only well-formed asks and names the sealed address', () => {
    expect(isAsk({ castlePack: 1, id: 3, op: 'finance.month' })).toBe(true)
    expect(isAsk({ castlePack: 2, id: 3, op: 'x' })).toBe(false)
    expect(isAsk({ id: 3, op: 'x' })).toBe(false)
    expect(isAsk(null)).toBe(false)
    expect(packAddress('finance', true)).toBe('http://castlepack.localhost/finance/')
    expect(packAddress('finance', false)).toBe('castlepack://localhost/finance/')
    expect(packAddress('../x', true)).toBe('http://castlepack.localhost/..%2Fx/')
  })

  it('says what never happens and what each permission means', () => {
    expect(NEVER.some((n) => /internet/.test(n)) && NEVER.some((n) => /terminal/.test(n))).toBe(true)
    expect(Object.keys(PERMISSION_WORDS).sort()).toEqual(['calendar', 'companion.search', 'files.drop', 'finance', 'library.book', 'library.topics', 'media.open'])
  })

  it('writes a plain report for a pack\'s maker, facts only', () => {
    const r = makerReport({ id: 'finance', name: 'Finance', problem: 'This pack asks for "terminal".', castle: '0.8.3', when: new Date('2026-11-28T00:10:00Z') })
    expect(r).toBe('Pack: Finance (finance)\nWhat happened: This pack asks for "terminal".\nCastle: 0.8.3\nWhen: 2026-11-28 00:10 UTC')
  })
})


describe('the CALENDAR pack (first tier)', () => {
  it('opens Castle\'s calendar doors only for a pack holding calendar', () => {
    expect(resolveAsk(['calendar'], 'calendar.range', { from: '2026-11-01', to: '2026-11-30' })).toEqual({ command: 'calendar_range', args: { from: '2026-11-01', to: '2026-11-30' } })
    expect(resolveAsk(['calendar'], 'calendar.event.skip', { id: 4, occurrence: '2026-11-28' })).toEqual({ command: 'calendar_event_skip', args: { id: 4, occurrence: '2026-11-28', undo: false } })
    expect(resolveAsk(['finance'], 'calendar.range', {}).error).toMatch(/did not ask for "calendar"/)
    expect(resolveAsk(['calendar'], 'calendar.event.save', {}).error).toBeTruthy()
    expect(PERMISSION_WORDS.calendar).toBeTruthy()
  })

  it('opens only the rooms a calendar item belongs to', () => {
    expect(resolveAsk(['calendar'], 'room.open', { room: 'projects' })).toEqual({ local: 'open-room', args: { room: 'projects' } })
    expect(resolveAsk(['calendar'], 'room.open', { room: 'settings' }).error).toBeTruthy()
    expect(resolveAsk(['calendar'], 'room.open', { room: 'dev' }).error).toBeTruthy()
  })
})

describe('RIDER and CASTER (first tier, his seal alone)', () => {
  const c = { pictures: new Set(), dropped: new Set(), pack: 'rider-caster', orbs: new Set(['rider', 'caster']) }

  it("asks for the books by title and a search in its own name, never another pack's", () => {
    expect(resolveAsk(['library.topics'], 'library.topics', { pack: 'someone-else' }, c)).toEqual({ command: 'pack_library_topics', args: { pack: 'rider-caster' } })
    expect(resolveAsk(['companion.search'], 'companion.search', { words: 'data sovereignty news', pack: 'x' }, c)).toEqual({ command: 'pack_companion_search', args: { pack: 'rider-caster', words: 'data sovereignty news', search: true } })
    expect(resolveAsk(['companion.search'], 'companion.search', { words: 'cast on these', search: false }, c).args.search).toBe(false)
    expect(resolveAsk(['companion.search'], 'companion.search', { words: '   ' }, c).error).toBe('That ask is not allowed.')
    expect(resolveAsk(['library.topics'], 'companion.search', { words: 'x' }, c).error).toMatch(/did not ask/)
  })

  it('keeps a small store of its own, always in its own name', () => {
    expect(resolveAsk([], 'store.set', { key: 'findings', value: [1], pack: 'other' }, c)).toEqual({ command: 'pack_store_set', args: { pack: 'rider-caster', key: 'findings', value: [1] } })
    expect(resolveAsk([], 'store.get', { key: 'findings' }, c)).toEqual({ command: 'pack_store_get', args: { pack: 'rider-caster', key: 'findings' } })
    expect(resolveAsk([], 'store.get', { key: 'x' }, { pictures: new Set(), dropped: new Set() }).error).toBe('That ask is not allowed.')
  })

  it('reads a book only through Castle asking first', () => {
    expect(resolveAsk(['library.book'], 'library.read', { title: 'Data Sovereignty' }, c)).toEqual({ local: 'confirm-read', args: { pack: 'rider-caster', title: 'Data Sovereignty' } })
    expect(resolveAsk(['library.topics'], 'library.read', { title: 'x' }, c).error).toMatch(/did not ask/)
    expect(resolveAsk(['library.book'], 'library.read', { title: '  ' }, c).error).toBe('That ask is not allowed.')
  })

  it("sets only its own orbs' badges", () => {
    expect(resolveAsk([], 'home.badge', { orb: 'rider', count: 3.4 }, c)).toEqual({ local: 'badge', args: { orb: 'rider', count: 3 } })
    expect(resolveAsk([], 'home.badge', { orb: 'someone', count: 1 }, c).error).toBe('That ask is not allowed.')
    expect(resolveAsk([], 'home.badge', { orb: 'rider', count: 5 }, { ...c, orbs: new Set() }).error).toBe('That ask is not allowed.')
  })
})
