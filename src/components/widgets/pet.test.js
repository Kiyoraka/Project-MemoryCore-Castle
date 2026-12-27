import { describe, expect, it } from 'vitest'
import { allPets, nextState, newPet, petFrom, PETS, rollYarn, settled, step } from './pet.js'

const see = (more = {}) => ({ dist: 10, still: 1, click: false, reply: false, ...more })
const after = (state, t, more) => nextState({ state, t }, see(more)).state

describe('what the pet does', () => {
  it('runs to a far pointer and sits when it is there', () => {
    expect(after('sit', 5, { dist: 200 })).toBe('run')
    expect(after('run', 1, { dist: 50 })).toBe('run')
    expect(after('run', 1, { dist: 20 })).toBe('sit')
  })
  it('naps when nothing moves, and wakes with a stretch', () => {
    expect(after('sit', 10, { still: 10 })).toBe('nap')
    expect(after('nap', 60, { still: 60 })).toBe('nap')
    expect(after('nap', 60, { still: 0 })).toBe('stretch')
    expect(after('stretch', 2)).toBe('sit')
  })
  it('swats at a press near it only, and is glad of a reply whatever it does', () => {
    expect(after('sit', 1, { click: true })).toBe('swat')
    expect(after('sit', 1, { click: true, dist: 400 })).toBe('run')
    for (const state of ['sit', 'run', 'nap', 'swat']) expect(after(state, 1, { reply: true })).toBe('happy')
  })
  it('walks all the way, naps, and settles so nothing has to be drawn', () => {
    const p = newPet(0, 0)
    for (let t = 0; t < 4; t += 0.016) step(p, 0.016, { target: { x: 300, y: 0 }, still: t })
    expect(Math.abs(p.x - 300)).toBeLessThan(40)
    for (let t = 4; t < 30; t += 0.016) step(p, 0.016, { target: { x: 300, y: 0 }, still: t })
    expect(p.state).toBe('nap')
    expect(settled(p)).toBe(true)
  })
})

describe('the yarn', () => {
  it.each([[16, 232, 210], [20, 1900, 420]])('is batted six times between %i and %i and the game ends', (a, b, force) => {
    const p = newPet((a + b) / 2, 0)
    const yarn = { x: b - 30, y: 0, vx: 0, turn: 0, hits: 0 }
    let hits = 0
    let done = false
    for (let t = 0; t < 60 && !done; t += 0.016) {
      const did = rollYarn(yarn, p, 0.016, a, b, force)
      if (did === 'hit') hits++
      done = did === 'done'
      expect(yarn.x).toBeGreaterThanOrEqual(a)
      expect(yarn.x).toBeLessThanOrEqual(b)
      step(p, 0.016, { target: { x: yarn.x - Math.sign(yarn.vx || p.dir) * 14, y: 0 }, click: did === 'hit' })
    }
    expect(done).toBe(true)
    expect(hits).toBe(6)
  })
})

describe('a pet the member makes', () => {
  it('draws whatever is missing or strange as its own default', () => {
    for (const odd of [undefined, {}, { tails: 'many', coat: 'red', shape: 'dragon', pattern: 7, name: '   ' }]) {
      const look = petFrom(odd)
      expect(look.label).toBe('My pet')
      expect(look.tails).toBe(1)
      expect(look.coat).toMatch(/^#[0-9a-f]{6}$/)
      expect(look.dark).toMatch(/^#[0-9a-f]{6}$/)
    }
    expect(petFrom({ tails: 40 }).tails).toBe(9)
  })
  it('curls a dog\'s one tail, glows in the marks\' colour, and takes a picture as it is', () => {
    expect(petFrom({ shape: 'dog' }).curl).toBe(true)
    expect(petFrom({ shape: 'dog', tails: 3 }).curl).toBe(false)
    expect(petFrom({ glow: true, marks: '#112233' }).glow).toBe('#112233')
    expect(petFrom({ name: 'Mochi', picture: 'data:x' })).toEqual({ label: 'Mochi', picture: 'data:x' })
  })
  it('stands after Castle\'s seven in the list', () => {
    const list = allPets([{ id: 'own-1', name: 'Yuki' }])
    expect(list).toHaveLength(Object.keys(PETS).length + 1)
    expect(list.at(-1)).toMatchObject({ id: 'own-1', own: true, look: { label: 'Yuki' } })
  })
})
