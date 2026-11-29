import { describe, expect, it } from 'vitest'
import sample from './sample-universe.json'
import {
  universeFrom,
  priceWords,
  ASTEROID_LINE,
  GROUPS_SHOWN,
  QUALITIES,
  ROOMS_SHOWN,
  circling,
  glowOf,
  kindOf,
  orbitOrder,
  planetLook,
  qualityFor,
  readUniverse,
  roomsOf,
  rulerWeight,
  rulersIn,
  searchUniverse,
  shownAndMore,
  sunGrowth,
  sunSpeed,
  weightOf,
} from './universe.js'

const item = (id, kind, blocks) => ({ id, title: id, kind, blocks })

describe('the universe', () => {
  it('reads rulers, their groups, rooms and what circles each room, and leaves everything else', () => {
    const u = readUniverse({
      sample: true,
      galaxies: [
        {
          key: 'MY',
          label: 'Malaysia',
          rulers: [
            {
              id: 'k',
              name: 'Kiyoraka',
              commitsYear: 32000,
              groups: [
                { key: 'create', label: 'Create', rooms: [{ key: 'photo', label: 'Photo', books: [{}], items: [item('retouch', 'workflow', 6), item('crop', 'workflow', 2), { title: 'no id' }, item('odd', 'gadget')] }] },
                { key: 'secret', label: 'Secret', private: true, rooms: [{ key: 'vault', items: [item('x', 'skill')] }] },
              ],
            },
          ],
        },
      ],
    })
    const kiyo = u.galaxies[0].rulers[0]
    expect(kiyo.commitsYear).toBe(32000)
    const photo = kiyo.groups[0].rooms[0]
    expect(photo.items.map((t) => [t.id, t.kind, t.blocks])).toEqual([
      ['retouch', 'workflow', 6],
      ['crop', 'workflow', 2],
      ['odd', 'technology', null],
    ])
    expect(photo.books).toBeUndefined() // books are not in the sky
    expect(kiyo.groups[1]).toMatchObject({ private: true, label: '', rooms: [] }) // a hidden group sends nothing
    expect(readUniverse(null)).toEqual({ sample: false, galaxies: [] })
  })

  it('makes a workflow of five blocks or fewer an asteroid, everything else a moon', () => {
    expect(ASTEROID_LINE).toBe(5)
    expect([kindOf(item('a', 'workflow', 5)), kindOf(item('b', 'workflow', 6)), kindOf(item('c', 'theme')), kindOf(item('d', 'workflow', null))]).toEqual(['asteroid', 'moon', 'moon', 'moon'])
    expect(kindOf(item('e', 'workflow', 6), 8)).toBe('asteroid') // the line is a setting
    const { moons, asteroids } = circling({ items: [item('w', 'world'), item('s', 'workflow', 2), item('t', 'workflow', 3)] })
    expect([moons.length, asteroids.length]).toEqual([1, 2])
  })

  it('weighs a room by its moons and half its asteroids, a group by its rooms, a hidden one as nothing', () => {
    const room = { items: [item('w', 'world'), item('s', 'workflow', 2), item('t', 'workflow', 3)] }
    expect(weightOf(room)).toBe(2)
    expect(weightOf({ rooms: [room, room] })).toBe(4)
    expect(weightOf({ private: true, rooms: [room] })).toBe(0)
    expect(glowOf({ private: true })).toBe(0.12)
    expect(glowOf({ rooms: [room] })).toBeGreaterThan(glowOf({ items: [] }))
  })

  it('orders the fullest first and names the rest as "and N more"', () => {
    const r = (key, n) => ({ key, items: Array.from({ length: n }, (_, i) => item(`${key}${i}`, 'theme')) })
    const rooms = [r('a', 1), r('b', 5), r('c', 3), r('d', 2)]
    expect(orbitOrder(rooms).map((x) => x.key)).toEqual(['b', 'c', 'd', 'a'])
    const { shown, more } = shownAndMore(rooms, 2)
    expect([shown.map((x) => x.key), more.map((x) => x.key)]).toEqual([['b', 'c'], ['d', 'a']])
    expect([GROUPS_SHOWN, ROOMS_SHOWN]).toEqual([8, 12])
  })

  it('keeps the sample sky in the new shape: his five groups, rooms as planets, a year of commits', () => {
    const u = readUniverse(sample)
    expect(u.galaxies.map((g) => g.label)).toEqual(['Malaysia', 'Indonesia', 'Japan', 'Singapore', 'Wanderers'])
    const kiyo = u.galaxies[0].rulers.find((r) => r.id === 'kiyoraka')
    expect(kiyo.groups.map((g) => g.key)).toEqual(['companion', 'work', 'create', 'connect', 'system'])
    expect(kiyo.commitsYear).toBe(32000)
    expect(roomsOf(kiyo).length).toBeGreaterThan(10)
    expect(roomsOf(kiyo).some((r) => circling(r).asteroids.length > 0)).toBe(true)
    expect(rulerWeight(kiyo)).toBeGreaterThan(10)
    const everyone = u.galaxies.flatMap((g) => g.rulers)
    expect(everyone.some((r) => r.state === 'dwarf') && everyone.some((r) => r.forming)).toBe(true)
    expect(everyone.some((r) => r.groups.some((g) => g.private))).toBe(true)
    expect(everyone.filter((r) => r.id !== 'kiyoraka').every((r) => /^Sample /.test(r.name))).toBe(true)
    expect(rulersIn(u.galaxies[0])).toBe(1)
  })

  it('gives each planet a look of its own, the same every visit, dark when hidden', () => {
    const a = planetLook('kiyoraka', 'photo')
    expect(planetLook('kiyoraka', 'photo')).toEqual(a)
    expect(['banded', 'rocky', 'icy', 'gas']).toContain(a.surface)
    const looks = ['photo', 'studio', 'theme', 'world', 'chat', 'dev', 'music', 'calendar', 'finance', 'automations', 'messaging', 'scriptorium'].map((k) => planetLook('kiyoraka', k))
    expect(new Set(looks.map((l) => l.colour)).size).toBeGreaterThan(3)
    expect(new Set(looks.map((l) => l.surface)).size).toBeGreaterThan(1)
    expect(looks.some((l) => l.ring)).toBe(true)
    expect(planetLook('kiyoraka', 'vault', true)).toMatchObject({ colour: '#2a3140', ring: false })
  })

  it('paces a sun by a year of commits - no ceiling - and sizes it by what it holds, capped', () => {
    expect(sunSpeed(10)).toBe(1)
    expect(sunSpeed(32000)).toBeCloseTo(4.5, 1)
    expect(sunSpeed(1e9)).toBeGreaterThan(sunSpeed(1e8))
    expect(sunSpeed(0)).toBe(0.5)
    expect(sunGrowth(0)).toBe(1)
    expect(sunGrowth(1e9)).toBe(1.5)
  })

  it('searches what circles the rooms, lights the way to it, never a hidden group', () => {
    const u = readUniverse(sample)
    const r = searchUniverse(u, 'portrait')
    expect(r.matches).toHaveLength(1)
    expect(r.matches[0]).toMatchObject({ kind: 'moon', item: { title: 'Portrait retouch' }, room: { key: 'photo' }, group: { key: 'create' } })
    expect([...r.lit].sort()).toEqual(['galaxy:MY', 'group:create', 'room:photo', 'ruler:kiyoraka'])
    expect(searchUniverse(u, 'crop').matches[0].kind).toBe('asteroid')
    expect(searchUniverse(u, 'vault').matches).toEqual([]) // inside a hidden group
    expect(searchUniverse(u, '   ')).toEqual({ lit: null, matches: [] })
    expect(searchUniverse(u, 'sample', 3).matches.length).toBe(3)
  })

  it('starts a modest computer low, a strong one high, reduced motion still', () => {
    expect(qualityFor({ cores: 4, gpu: 'ANGLE (NVIDIA GeForce RTX 3060)' })).toBe('low')
    expect(qualityFor({ cores: 16, gpu: 'ANGLE (NVIDIA GeForce RTX 4070)' })).toBe('high')
    expect(qualityFor({ cores: 8, gpu: 'something new' })).toBe('medium')
    expect(qualityFor({ cores: 16, gpu: 'Google SwiftShader' })).toBe('still')
    expect(qualityFor({ cores: 16, gpu: 'NVIDIA', reducedMotion: true })).toBe('still')
    expect(Object.keys(QUALITIES)).toEqual(['still', 'low', 'medium', 'high'])
    // a lower quality never draws more pixels or more frames than a higher one
    const order = ['still', 'low', 'medium', 'high'].map((k) => QUALITIES[k])
    for (let i = 1; i < order.length; i++) {
      expect(order[i].ratio).toBeGreaterThanOrEqual(order[i - 1].ratio)
      expect(order[i].fps).toBeGreaterThanOrEqual(order[i - 1].fps)
    }
    expect(QUALITIES.medium.ratio).toBe(1)
  })
})

describe('a technology has its price and a room its place', () => {
  it('reads a price in points, free at 0, none when unsaid or wrong', () => {
    const u = readUniverse({ galaxies: [{ key: 'MY', rulers: [{ id: 'a', groups: [{ key: 'g', rooms: [{ key: 'r', requires: ['q', '', 7], items: [
      { id: 'x', price: 300 }, { id: 'y', price: 0 }, { id: 'z' }, { id: 'w', price: -5 },
    ] }] }] }] }] })
    const room = u.galaxies[0].rulers[0].groups[0].rooms[0]
    expect(room.items.map((t) => t.price)).toEqual([300, 0, null, null])
    expect(room.items.map(priceWords)).toEqual(['300 points', 'Free', 'No price yet', 'No price yet'])
    expect(room.requires).toEqual(['q'])
    expect(priceWords({ price: 1500 })).toBe('1,500 points')
  })

  it('prices every technology of the sample sky', () => {
    const u = readUniverse(sample)
    const items = u.galaxies.flatMap((g) => g.rulers.flatMap((r) => r.groups.flatMap((gr) => gr.rooms.flatMap((ro) => ro.items))))
    expect(items.length).toBeGreaterThan(0)
    expect(items.every((t) => Number.isFinite(t.price))).toBe(true)
  })
})

describe('the real universe (Stage 5, the Portfolio\'s E.151)', () => {
  const read = {
    galaxies: [
      { key: 'MY', label: 'Malaysia', rulers: [
        { id: 'SA-000072', name: 'Kiyoraka', state: 'shining', forming: false, score: 100, groups: [
          { key: 'create', label: 'Create', private: false, rooms: [
            { key: 'photo', label: 'Photo', private: false, requires: [], items: [
              { id: '42', title: 'Portrait retouch', kind: 'workflow', blocks: 6, price: 300, audience: 'everyone' },
              { id: '51', title: 'Aurora', kind: 'theme', audience: 'rulers' },
            ] },
          ] },
          { key: 'hidden-1', private: true },
        ] },
      ] },
    ],
  }

  it('reads the contract\'s shape: string ids, money-only, rulers-only, absent commits, a hidden group', () => {
    const u = readUniverse(read)
    const kiyo = u.galaxies[0].rulers[0]
    expect(u.sample).toBe(false)
    expect(kiyo.commitsYear).toBe(0) // absent: the slowest pace
    const items = kiyo.groups[0].rooms[0].items
    expect(items.map((t) => [t.id, t.price, t.audience])).toEqual([['42', 300, 'everyone'], ['51', null, 'rulers']])
    expect(kiyo.groups[1]).toMatchObject({ key: 'hidden-1', private: true, label: '', rooms: [] })
  })

  it('never shows a member a sample ruler: the sample only in a developer build', async () => {
    const fails = () => Promise.reject(new Error('The Portfolio could not be reached.'))
    const member = await universeFrom(fails, sample, false)
    expect(member.universe.galaxies).toEqual([])
    expect(member.problem).toMatch(/could not be read/)
    const dev = await universeFrom(fails, sample, true)
    expect(dev.universe.sample).toBe(true)
    const real = await universeFrom(() => Promise.resolve(read), sample, false)
    expect(real.universe.galaxies[0].rulers[0].name).toBe('Kiyoraka')
  })
})
