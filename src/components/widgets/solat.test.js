import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { dayInMalaysia, findZones, hijriText, leftWords, newCode, nextPrayer, REMIND } from './solat.js'

const day = (date) => ({ date, hijri: '1448-07-17', imsak: '05:54', subuh: '06:04', syuruk: '07:14', zohor: '13:17', asar: '16:40', maghrib: '19:14', isyak: '20:29' })
const days = [day('2026-12-27'), day('2026-12-28')]
const myt = (text) => Date.parse(`${text}+08:00`)

describe("the SOLAT card's words", () => {
  it('finds the next prayer on the clock of Malaysia, and Syuruk is not one', () => {
    expect(nextPrayer(days, myt('2026-12-27T06:30:00'))).toEqual({ key: 'zohor', name: 'Zohor', time: '13:17', tomorrow: false, left: 407 })
    expect(nextPrayer(days, myt('2026-12-27T13:16:01')).left).toBe(1)
    expect(nextPrayer(days, myt('2026-12-27T13:17:00')).key).toBe('asar')
    expect(nextPrayer(days, myt('2026-12-27T22:00:00'))).toMatchObject({ key: 'subuh', tomorrow: true, left: 484 })
    expect(nextPrayer([days[0], null], myt('2026-12-27T22:00:00'))).toBeNull()
    expect(nextPrayer([null, days[1]], myt('2026-12-28T05:00:00'))).toMatchObject({ key: 'subuh', tomorrow: false })
  })

  it('says how long, and the dates', () => {
    expect([1, 59, 60, 125].map(leftWords)).toEqual(['in 1 min', 'in 59 min', 'in 1 h', 'in 2 h 5 min'])
    expect(hijriText('1448-07-17')).toBe('17 Rejab 1448')
    expect(hijriText(undefined)).toBe('')
    expect(dayInMalaysia(Date.parse('2026-12-26T17:00:00Z'))).toBe('2026-12-27')
  })

  it('finds a zone by code, state or town, and takes a code the list does not have', () => {
    const zones = [{ code: 'SGR01', state: 'Selangor', places: 'Gombak, Petaling' }, { code: 'KTN01', state: 'Kelantan', places: 'Kota Bharu' }]
    expect(findZones(zones, 'selangor petal').map((z) => z.code)).toEqual(['SGR01'])
    expect(findZones(zones, 'ktn')).toHaveLength(1)
    expect(findZones(zones, '')).toHaveLength(2)
    expect(newCode(zones, ' sgr07 ')).toBe('SGR07')
    expect([newCode(zones, 'sgr01'), newCode(zones, 'petaling')]).toEqual(['', ''])
  })

  it('offers the minutes the core keeps', () => {
    const core = readFileSync('src-tauri/src/solat.rs', 'utf8').match(/REMIND: \[u8; \d+\] = \[([^\]]+)\]/)[1]
    expect(core.split(',').map(Number)).toEqual(REMIND)
  })
})
