// Settings > Rooms > BROWSER, "Block ads": the one line under the switch, from Castle's own
// state (browser_ads_state): what it does while off, then the list and what it refused.

/** The line under the Block ads switch. `state` is browser_ads_state's answer, or null before it came. */
export function adsLine(state, on) {
  if (!on) {
    return 'Refuses what pages pull in from known ad, tracker and adult sites; never the page you opened. On Windows. Applies to pages opened after you switch it on.'
  }
  if (state?.problem) return state.problem
  if (!state?.hosts) return 'Fetching the list (a few megabytes, once a week)…'
  const day = state.updated ? new Date(state.updated * 1000).toLocaleDateString(undefined, { day: 'numeric', month: 'short' }) : ''
  const refused = `${state.blocked.toLocaleString('en-US')} ${state.blocked === 1 ? 'request' : 'requests'} refused since Castle opened.`
  return `${state.hosts.toLocaleString('en-US')} hosts listed${day ? `, updated ${day}` : ''}. ${refused}`
}
