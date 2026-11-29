import { describe, expect, it } from 'vitest'
import { FROM_RULERS, MY_TECH, OFFER_WORDS, edgesOf, landsIn, offerStates, researchButtons, skyResearch, myRuler, myTechGroups, placesOf, priceWords, rowsOf, skyChips, skyKey, skyTab, techKindWords, treeTabs } from './techtree.js'

const book = (ref, requires = [], extra = {}) => ({ ref, title: ref.toUpperCase(), requires, ...extra })

describe('the tech tree', () => {
  it('sets each row by the deepest book it needs, roots on top', () => {
    const books = [book('map'), book('doors', ['map']), book('fcm', ['doors']), book('build', ['map']), book('live', ['build', 'fcm'])]
    const rows = rowsOf(books)
    expect(Object.fromEntries(rows)).toEqual({ map: 0, doors: 1, fcm: 2, build: 1, live: 3 })
  })

  it('lets an outside requirement lock a book without moving it, and survives a circle', () => {
    expect(Object.fromEntries(rowsOf([book('a', ['elsewhere'])]))).toEqual({ a: 0 })
    const circle = rowsOf([book('a', ['b']), book('b', ['a']), book('c', ['c'])])
    expect([...circle.keys()].sort()).toEqual(['a', 'b', 'c'])
    expect(circle.get('c')).toBe(0)
  })

  it('places books under what they need and draws one line per requirement', () => {
    const books = [book('map'), book('left'), book('doors', ['map']), book('side', ['left'])]
    const { places, width, height } = placesOf(books)
    expect(height).toBe(2)
    expect(width).toBe(2)
    expect(places.left.col).toBe(0) // by title in the top row: LEFT before MAP
    expect(places.side.col).toBe(0) // under LEFT
    expect(places.doors.col).toBe(1) // under MAP
    expect(edgesOf(books, places)).toEqual([
      { from: 'map', to: 'doors' },
      { from: 'left', to: 'side' },
    ])
    expect(placesOf([])).toEqual({ places: {}, width: 0, height: 0 })
  })

  it('names prices in points', () => {
    expect([priceWords(0), priceWords(1), priceWords(1000), priceWords(null)]).toEqual(['Free', '1 point', '1,000 points', ''])
  })
})

describe('a planet of the sky on the tree', () => {
  const ruler = { id: 'kiyoraka', name: 'Kiyoraka' }
  const group = {
    key: 'create',
    label: 'Create',
    rooms: [
      { key: 'photo', label: 'Photo', requires: [], items: [{ id: 'crop', title: 'Auto crop', kind: 'workflow', blocks: 2, price: 100 }] },
      { key: 'studio', label: 'Studio', requires: ['photo', 'gone', 'studio'], items: [] },
      { key: 'vault', label: '', private: true, requires: [], items: [] },
    ],
  }

  it('makes the group a tab and its rooms chips, hidden rooms left out', () => {
    expect(skyTab(ruler, group)).toEqual({ key: 'sky:kiyoraka:create', label: 'Kiyoraka \u203a Create', count: 2, sky: true })
    expect(skyKey(ruler, group)).toBe('sky:kiyoraka:create')
    const chips = skyChips(group)
    expect(chips.map((c) => c.ref)).toEqual(['room:photo', 'room:studio'])
    expect(chips[1].requires).toEqual(['room:photo']) // only rooms of this group, never itself
    expect(chips[0].subtitle).toBe('Auto crop') // the search finds a room by what it holds
    expect(chips[0].room.items[0].price).toBe(100)
  })

  it('places a room after the room it requires', () => {
    const rows = rowsOf(skyChips(group))
    expect(rows.get('room:studio')).toBe(rows.get('room:photo') + 1)
  })

  it('says what a smaller technology is', () => {
    expect(techKindWords({ kind: 'workflow', blocks: 4 })).toBe('Workflow \u00b7 4 blocks')
    expect(techKindWords({ kind: 'workflow', blocks: 1 })).toBe('Workflow \u00b7 1 block')
    expect(techKindWords({ kind: 'skill', blocks: null })).toBe('Skill')
    expect(techKindWords({})).toBe('Technology')
  })
})

describe('the tree holds only technology: my groups, then an opened ruler', () => {
  const kiyo = { id: 'kiyoraka', name: 'Kiyoraka', state: 'shining', forming: false, groups: [
    { key: 'work', label: 'Work', rooms: [] },
    { key: 'vault', label: '', private: true, rooms: [] },
  ] }
  const other = { id: 'sample-1', name: 'Aria', state: 'shining', forming: false, groups: [{ key: 'create', label: 'Create', rooms: [] }] }
  const passed = { id: 'old', name: 'Old', state: 'dwarf', forming: false, groups: [] }
  const universe = { galaxies: [{ key: 'MY', rulers: [kiyo, other, passed] }] }

  it('finds my ruler by the GitHub login on my card, in any case', () => {
    expect(myRuler(universe, 'Kiyoraka')).toBe(kiyo)
    expect(myRuler(universe, 'KIYORAKA')).toBe(kiyo)
    expect(myRuler(universe, '')).toBe(null)
    expect(myRuler(universe, 'nobody')).toBe(null)
    expect(myRuler(universe, 'old')).toBe(null) // a ruler who has passed has no tree to research from
  })

  it('makes a tab of each of my groups, then the opened ruler when not mine', () => {
    expect(treeTabs(kiyo, null).map((t) => t.key)).toEqual(['sky:kiyoraka:work'])
    expect(treeTabs(kiyo, { ruler: other, group: other.groups[0] }).map((t) => t.key)).toEqual(['sky:kiyoraka:work', 'sky:sample-1:create'])
    expect(treeTabs(kiyo, { ruler: kiyo, group: kiyo.groups[0] })).toHaveLength(1) // my own planet is already a tab
    expect(treeTabs(null, { ruler: other, group: other.groups[0] }).map((t) => t.label)).toEqual(['Aria \u203a Create'])
  })
})

describe('MY TECH: what a ruler made', () => {
  it('groups by kind in a fixed order, private unless the Portfolio says otherwise', () => {
    const items = [
      { kind: 'workflow', id: 'crop', title: 'Auto crop', blocks: 2 },
      { kind: 'theme', id: 'aurora', title: 'Aurora' },
      { kind: 'skill', id: 'mine/greet', title: 'greet' },
    ]
    const groups = myTechGroups(items, { 'theme:aurora': 'sale' })
    expect(groups.map((g) => g.label)).toEqual(['Themes', 'Skills', 'Workflows'])
    expect(groups[0].items[0].state).toBe('sale')
    expect(groups[2].items[0].state).toBe('private')
    expect(OFFER_WORDS.review).toBe('In review')
    expect(myTechGroups([])).toEqual([])
    expect(MY_TECH).toBe('my-tech')
  })
})

describe('the Portfolio says where each offer stands', () => {
  it('reads offers/mine into the states My tech shows', () => {
    const states = offerStates([
      { id: 7, kind: 'theme', itemRef: 'aurora', status: 'on-sale' },
      { id: 8, kind: 'workflow', itemRef: 'crop', status: 'private', note: '' },
      { id: 9, kind: 'skill', itemRef: 'mine/greet', status: 'rejected', note: 'It needs a clearer picture.' },
      { id: 10, kind: 'world', itemRef: 'isle', status: 'pending' },
    ])
    expect(states['theme:aurora']).toEqual({ state: 'sale', id: 7, note: '' })
    expect(states['workflow:crop'].state).toBe('approved')
    expect(states['skill:mine/greet']).toMatchObject({ state: 'rejected', note: 'It needs a clearer picture.' })
    const groups = myTechGroups([{ kind: 'world', id: 'isle', title: 'Isle' }, { kind: 'world', id: 'new', title: 'New' }], states)
    expect(groups[0].items.map((t) => [t.id, t.state, t.offerId])).toEqual([['isle', 'review', 10], ['new', 'private', null]])
  })
})

describe('research a ruler\'s item', () => {
  it('offers the buttons the ruler chose, and install once it is yours', () => {
    const base = { id: 5, kind: 'theme', title: 'Aurora', pointsPrice: 300, buyerPaysUsd: 3.3, owned: false, locked: false, gift: false }
    expect(researchButtons({ ...base, paidBy: 'points' }).map((b) => b.label)).toEqual(['Research (300 points)'])
    expect(researchButtons({ ...base, paidBy: 'money' }).map((b) => b.label)).toEqual(['Buy for $3.30'])
    expect(researchButtons({ ...base, paidBy: 'either' }).map((b) => b.act)).toEqual(['points', 'money'])
    expect(researchButtons({ ...base, gift: true }).map((b) => b.label)).toEqual(['Get it free'])
    expect(researchButtons({ ...base, owned: true }).map((b) => b.act)).toEqual(['install', 'report'])
    expect(researchButtons({ ...base, locked: true, paidBy: 'points' })).toEqual([])
    expect([landsIn('theme'), landsIn('workflow'), landsIn('odd')]).toEqual(['THEME', 'STUDIO', 'Castle'])
    expect(FROM_RULERS).toBe('from-rulers')
  })
})

describe('research from the sky (Stage 5)', () => {
  it('goes through the shelf for his packs and the tree for a ruler\'s things', () => {
    expect(skyResearch({ id: 'pack:calendar', price: 0 })).toEqual({ how: 'pack', label: 'Install', id: 'calendar' })
    expect(skyResearch({ id: 'pack:story', price: 300 })).toMatchObject({ how: 'pack', label: 'Research (300 points)' })
    expect(skyResearch({ id: '42', price: 0 })).toEqual({ how: 'points', label: 'Get it free', id: '42' })
    expect(skyResearch({ id: '42', price: 1200 })).toEqual({ how: 'points', label: 'Research (1,200 points)', id: '42' })
    expect(skyResearch({ id: '51', price: null })).toEqual({ how: 'money', label: 'Buy', id: '51' })
  })
})
