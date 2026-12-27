// The SOLAT card's words, kept pure so they are tested. Malaysia's clock is UTC+8 all year, whatever this
// computer's clock is set to. Every time shown is JAKIM's (solat.rs); nothing here works one out.

export const PRAYERS = [
  ['subuh', 'Subuh'],
  ['syuruk', 'Syuruk'],
  ['zohor', 'Zohor'],
  ['asar', 'Asar'],
  ['maghrib', 'Maghrib'],
  ['isyak', 'Isyak'],
]

/** Minutes before each prayer the reminder may come; 0 is off (REMIND in solat.rs). */
export const REMIND = [0, 5, 10, 15, 20, 30]

const HIJRI_MONTHS = ['Muharam', 'Safar', 'Rabiulawal', 'Rabiulakhir', 'Jamadilawal', 'Jamadilakhir', 'Rejab', 'Syaaban', 'Ramadan', 'Syawal', 'Zulkaedah', 'Zulhijah']

/** The moment of a day's time in Malaysia, in milliseconds. */
const at = (day, key) => Date.parse(`${day.date}T${day[key]}:00+08:00`)

/** Today's date in Malaysia, "2026-12-27". */
export const dayInMalaysia = (now) => new Date(now + 8 * 3600e3).toISOString().slice(0, 10)

/** The next prayer (Syuruk is not one) in the days given: { key, name, time, tomorrow, left } with `left` in minutes, or null. */
export function nextPrayer(days, now) {
  for (const day of days.filter(Boolean)) {
    for (const [key, name] of PRAYERS) {
      const left = at(day, key) - now
      if (key !== 'syuruk' && left > 0) return { key, name, time: day[key], tomorrow: day.date > dayInMalaysia(now), left: Math.ceil(left / 60e3) }
    }
  }
  return null
}

export const leftWords = (minutes) => (minutes < 60 ? `in ${minutes} min` : `in ${Math.floor(minutes / 60)} h${minutes % 60 ? ` ${minutes % 60} min` : ''}`)

/** "1448-07-17" as "17 Rejab 1448". */
export function hijriText(hijri) {
  const [year, month, day] = String(hijri ?? '').split('-').map(Number)
  return HIJRI_MONTHS[month - 1] && day ? `${day} ${HIJRI_MONTHS[month - 1]} ${year}` : ''
}

/** The zones a search finds: every word in the code, the state or the places. */
export function findZones(zones, text) {
  const words = String(text).toLowerCase().split(/\s+/).filter(Boolean)
  return zones.filter((z) => words.every((w) => `${z.code} ${z.state} ${z.places}`.toLowerCase().includes(w)))
}

/** A code typed in full that the list does not have (JAKIM's newest zones), else "". */
export function newCode(zones, text) {
  const code = String(text).trim().toUpperCase()
  return /^[A-Z]{3}\d\d$/.test(code) && !zones.some((z) => z.code === code) ? code : ''
}
