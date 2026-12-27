// Settings > Rooms > BROWSER, "Block ads": the line under the switch from Castle's own state
// (browser_ads_state), and the member's two lists as the text of a box, one site per line.

const count = (n, one, many) => `${n.toLocaleString('en-US')} ${n === 1 ? one : many}`

/** The line under the Block ads switch. `state` is browser_ads_state's answer, or null before it came. */
export function adsLine(state, on) {
  if (!on) {
    return 'Refuses the ads and trackers a page pulls in from other sites, by Castle\'s own rules and what it learns from your browsing here. No list is fetched and nothing is sent. On Windows; applies to pages opened after you switch it on.'
  }
  if (!state) return 'On for pages opened from now.'
  const learned = state.learned.length ? `${count(state.learned.length, 'site', 'sites')} learned from your browsing` : 'Nothing learned from your browsing yet'
  const watched = state.watched ? `, ${state.watched.toLocaleString('en-US')} more being watched` : ''
  return `${learned}${watched}. ${count(state.blocked, 'request', 'requests')} refused since Castle opened.`
}

/** The sites Castle learned to refuse, as one line; a long list is cut with a count of the rest. */
export function learnedLine(sites, most = 12) {
  const shown = sites.slice(0, most).join(', ')
  return sites.length > most ? `Learned: ${shown} and ${sites.length - most} more.` : `Learned: ${shown}.`
}

/** The box's text as a list: one site per line, blank lines left out. The core keeps only real hosts. */
export function ownLines(text) {
  return String(text ?? '').split(/\r?\n/).map((line) => line.trim()).filter(Boolean)
}

/** A kept list as the box's text. */
export function ownText(list) {
  return (list ?? []).join('\n')
}

/** What keeps the search sites' box from being saved, or ''. The core keeps only whole lines ("name address-with-%s"), each
 * name once, at most 40 of 500 characters (browser_sites.rs): anything else is said here, never dropped. */
export function badSite(lines) {
  const names = new Set()
  for (const line of lines) {
    const [, name, address] = line.match(/^([\p{L}\p{N}_-]{1,20})\s+(https?:\/\/[\p{L}\p{N}.\-_:[\]]+[/?]\S*%s\S*)$/u) ?? []
    if (!name) return `Not whole yet: ${line}`
    if ([...address].length > 500) return `Too long an address: ${name}`
    if (names.has(name.toLowerCase())) return `Two sites have this name: ${name}`
    names.add(name.toLowerCase())
  }
  return names.size > 40 ? 'At most 40 sites.' : ''
}

export function sameList(a, b) {
  return a.length === (b ?? []).length && a.every((line, i) => line === b[i])
}
