import { describe, expect, it } from 'vitest'
import { canPostIn, landingRoom, newerLines, openRooms, rememberRoom, rememberedRoom, roomClosedRefusal, roomInfo, roomKey, roomOf, roomTabs } from './chatrooms.js'

describe("CHAT's three rooms", () => {
  it('knows the three keys, lowest first, and nothing else', () => {
    expect(roomKey(' Square ')).toBe('square')
    expect(roomKey('hall')).toBe(null)
    expect(roomInfo('court').name).toBe("Ruler's Court")
    expect(roomInfo(undefined).key).toBe('banquet')
    expect(roomOf({ room: 'square' })).toBe('square')
    expect(roomOf({})).toBe('banquet')
    expect(roomOf('court')).toBe('court')
  })

  it("reads the open rooms from /me first, else from the reader, in the rooms' order", () => {
    const me = { rooms: [{ key: 'banquet', name: "Lord's Banquet" }, { key: 'square', name: 'Town Square' }] }
    expect(openRooms(me, ['court'])).toEqual(['square', 'banquet'])
    expect(openRooms({ rooms: [] }, ['banquet', 'square'])).toEqual(['square', 'banquet'])
    expect(openRooms(null, ['nope'])).toEqual([])
  })

  it('shows a room above the reach as a closed door with its short line', () => {
    const tabs = roomTabs(['square'])
    expect(tabs.map((t) => [t.name, t.open])).toEqual([['Town Square', true], ["Lord's Banquet", false], ["Ruler's Court", false]])
    expect(tabs[1].closed).toBe('For Lords and Rulers')
    expect(tabs[2].closed).toBe('Rulers only')
  })

  it('lands a civilian in the Town Square, others in the room last shown, else the Banquet', () => {
    expect(landingRoom(['square'], 'court')).toBe('square')
    expect(landingRoom(['square', 'banquet'], 'square')).toBe('square')
    expect(landingRoom(['square', 'banquet'], 'court')).toBe('banquet')
    expect(landingRoom(['square', 'banquet', 'court'], null)).toBe('banquet')
    expect(landingRoom([], 'square')).toBe('banquet')
  })

  it('reads canPost per room and tells a closed room from a sign-out', () => {
    const me = { rooms: [{ key: 'square', canPost: true }, { key: 'banquet', canPost: false }] }
    expect(canPostIn(me, 'square')).toBe(true)
    expect(canPostIn(me, 'banquet')).toBe(false)
    expect(canPostIn({}, 'court')).toBe(true)
    expect(roomClosedRefusal({ kind: 'locked', message: "The Ruler's Court is not open to you" })).toBe(true)
    expect(roomClosedRefusal({ kind: 'locked', message: 'This room is for MemoryCore Foundation members' })).toBe(false)
  })

  it('gives a tab its dot only for lines newer than the room already held', () => {
    expect(newerLines([], [{ id: 5 }])).toEqual([]) // a first read is history, not news
    expect(newerLines([{ id: 5 }], [{ id: 3 }, { id: 7 }])).toEqual([{ id: 7 }])
  })

  it('remembers the room last shown, and survives blocked storage', () => {
    const box = new Map()
    const storage = { getItem: (k) => box.get(k) ?? null, setItem: (k, v) => box.set(k, v) }
    expect(rememberedRoom(storage)).toBe(null)
    rememberRoom('court', storage)
    expect(rememberedRoom(storage)).toBe('court')
    rememberRoom('hall', storage)
    expect(rememberedRoom(storage)).toBe('court')
    const blocked = { getItem: () => { throw new Error('no') }, setItem: () => { throw new Error('no') } }
    expect(rememberedRoom(blocked)).toBe(null)
    expect(() => rememberRoom('square', blocked)).not.toThrow()
  })
})
