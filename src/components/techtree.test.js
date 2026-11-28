import { describe, expect, it } from 'vitest'
import { edgesOf, placesOf, priceWords, researchState, rowsOf, shelfTabs, sizeWords, skyChips, skyKey, skyTab, techKindWords } from './techtree.js'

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

  it('says why RESEARCH waits, and lets it go only when it can', () => {
    const byRef = new Map([['map', book('map', [], { title: 'The map' })]])
    const tree = { researchOpen: true, balance: 150, signedIn: true }
    expect(researchState(book('d', [], { state: 'available', pointsPrice: 100 }), tree)).toEqual({ can: true, why: '' })
    expect(researchState(book('d', [], { state: 'available', pointsPrice: 200 }), tree).why).toBe('You need 50 more points.')
    expect(researchState(book('d', [], { state: 'available', pointsPrice: 100 }), { ...tree, researchOpen: false }).why).toBe('Research opens soon.')
    expect(researchState(book('d', ['map'], { state: 'locked', waitingFor: ['map'] }), tree, byRef).why).toBe('Research The map first.')
    expect(researchState(book('d', [], { state: 'locked', waitingFor: ['mobile/books/far'] }), tree).why).toBe('Research far first.')
    expect(researchState(book('d', [], { state: 'owned' }), tree).can).toBe(false)
    expect(researchState(book('d', [], { state: 'free' }), tree).can).toBe(false)
    expect(researchState(book('d', [], { state: 'signin' }), tree).why).toBe('Sign in with your Library card to research.')
    expect(researchState(book('d', [], { state: 'unpriced' }), tree).can).toBe(false)
    expect(researchState(null, tree)).toEqual({ can: false, why: '' })
  })

  it('names prices, sizes and the shelf tabs', () => {
    expect([priceWords(0), priceWords(1), priceWords(1000), priceWords(null)]).toEqual(['Free', '1 point', '1,000 points', ''])
    expect([sizeWords(0), sizeWords(300), sizeWords(86_000), sizeWords(3_000_000)]).toEqual(['', '1 KB', '84 KB', '2.9 MB'])
    const tabs = shelfTabs([{ shelf: 'mobile' }, { shelf: 'mobile' }, { shelf: 'odd-one' }], [{ key: 'workflow', label: 'Workflow' }, { key: 'mobile', label: 'Mobile' }])
    expect(tabs).toEqual([
      { key: 'mobile', label: 'Mobile', count: 2 },
      { key: 'odd-one', label: 'Odd One', count: 1 },
    ])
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
