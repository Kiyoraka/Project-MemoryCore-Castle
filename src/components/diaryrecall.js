// DIARY > Find a memory: the pure parts (how a found day and what found it are said).

/** "Tue 17 Nov 2026"; "Earlier" for a page with no date. */
export function recallDay(date) {
  if (!date) return 'Earlier'
  const d = new Date(`${date}T00:00:00`)
  if (Number.isNaN(d.getTime())) return date
  const part = (o) => d.toLocaleDateString('en-GB', o)
  return `${part({ weekday: 'short' })} ${d.getDate()} ${part({ month: 'short' })} ${d.getFullYear()}`
}

/** "by build, passed and meaning" -> "by: build, passed · and by meaning". */
export function recallBy(by = []) {
  const words = by.filter((w) => w !== 'meaning')
  const meaning = by.includes('meaning')
  if (words.length && meaning) return `by: ${words.join(', ')} · and by meaning`
  if (meaning) return 'by meaning'
  return words.length ? `by: ${words.join(', ')}` : ''
}

/** The page the reader opens for a found day. */
export function pageOf(found) {
  return { file: found.file, title: found.title, date: found.date ?? null }
}
