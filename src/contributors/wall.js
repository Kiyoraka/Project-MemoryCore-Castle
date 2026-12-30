// Settings > About's contributors wall, kept pure so it is tested: the counted people joined with
// the hand-written names and lists, in count order, the first `limit` shown until "Show all". A
// problem reported in private counts as one merged pull request (reports.js).

export const WALL_LIMIT = 8
export const NO_LIST = 'Thank you for your pull requests.'

// "Bernard Choong" -> "BC", "OneNonly148" -> "ON", "rin" -> "R".
export function initialsOf(name = '') {
  const words = String(name).trim().split(/[\s_-]+/).filter(Boolean)
  if (words.length > 1) return (words[0][0] + words[1][0]).toUpperCase()
  const word = words[0] || '?'
  const caps = word.match(/[A-Z]/g)
  return (caps && caps.length > 1 ? caps.slice(0, 2).join('') : word[0]).toUpperCase()
}

// Everyone who sent something, each once: their merged pull requests and what they reported in private.
export function counted(counts, reports = []) {
  const all = new Map()
  const add = (login, given) => {
    const key = login.toLowerCase()
    all.set(key, { login, merged: 0, reports: 0, ...all.get(key), ...given })
  }
  for (const p of counts?.people || []) if (p?.login && p.merged > 0) add(p.login, p)
  for (const r of reports || []) if (r?.login && r.found > 0) add(r.login, { reports: r.found, login: all.get(r.login.toLowerCase())?.login ?? r.login })
  return [...all.values()].map((p) => ({ ...p, count: p.merged + p.reports }))
}

// -> { total, merged, hidden, people: [{ login, name, count, merged, reports, built, thanks, initials }] }
export function wall(counts, people = {}, { all = false, limit = WALL_LIMIT, reports = [] } = {}) {
  const everyone = counted(counts, reports)
    .sort((a, b) => b.count - a.count || a.login.localeCompare(b.login))
    .map(({ login, count, merged, reports: found, built: fromTitles }) => {
      const known = people[login] || {}
      const name = known.name || login
      // a list written by hand wins; else their own merged titles (counts.json); else the thank-you
      const built = known.built?.length ? known.built : fromTitles?.length ? fromTitles : [NO_LIST]
      return { login, name, count, merged, reports: found, built, thanks: known.thanks ?? null, initials: initialsOf(name) }
    })
  const shown = all ? everyone : everyone.slice(0, limit)
  return {
    total: everyone.length,
    merged: everyone.reduce((sum, p) => sum + p.merged, 0),
    hidden: everyone.length - shown.length,
    people: shown,
  }
}

// The founder as a wall entry: no count, the Founder mark instead.
export function founderEntry(founder) {
  if (!founder?.login) return null
  const name = founder.name || founder.login
  return { login: founder.login, name, merged: 0, founder: true, built: founder.built?.length ? founder.built : [], initials: initialsOf(name) }
}

export const contributorsLine = (n) => `${n} ${n === 1 ? 'contributor' : 'contributors'}`
export const mergedLine = (n) => `${n} merged`
/** "5 merged", "14 reports", or both. */
export const givenLine = ({ merged = 0, reports = 0 }) => [merged && mergedLine(merged), reports && `${reports} ${reports === 1 ? 'report' : 'reports'}`].filter(Boolean).join(' · ')
/** Everyone with a special thanks, whether or not the wall has room for them now: [{ login, name, for, url }]. */
export const thanksOf = (people = {}) => Object.entries(people).filter(([, p]) => p.thanks).map(([login, p]) => ({ login, name: p.name || login, ...p.thanks }))
