// Settings > Models (S-1129-8, his design A): one tab per CLI, each kind of session on its model and
// effort, the CATALOG beside it. The pure parts.

/** The tabs, in Settings' own order; the CLI the member uses opens first. */
export const CLI_TABS = [
  { id: 'claude', label: 'Claude Code' },
  { id: 'codex', label: 'Codex' },
  { id: 'gemini', label: 'Gemini' },
  { id: 'grok', label: 'Grok' },
]

/** The tab to open: the CLI in use, else Claude Code. */
export function firstTab(cli) {
  return CLI_TABS.some((t) => t.id === cli) ? cli : 'claude'
}

/** The words on an effort chip. */
export const EFFORT_WORDS = { minimal: 'Minimal', low: 'Low', medium: 'Med', high: 'High', xhigh: 'XHigh', max: 'Max' }

/** Five dots, `rank` of them lit (an unknown model shows none). */
export function dots(rank) {
  const n = Math.max(0, Math.min(5, Number(rank) || 0))
  return Array.from({ length: 5 }, (_, i) => i < n)
}

/**
 * The options of a seat's model list: the catalog's models, and the seat's own choice when the
 * catalog does not hold it (a model the member picked before, kept and shown as it is).
 */
export function modelOptions(models = [], chosen = null) {
  const options = models.map((m) => ({ value: m.id, label: m.name }))
  if (chosen && !options.some((o) => o.value === chosen)) options.unshift({ value: chosen, label: chosen })
  return options
}

/** The line under the page's title: what the list is, or why it is the short one. */
export function listLine(tab) {
  if (!tab) return ''
  if (tab.fixed) return 'Castle cannot choose a model for this CLI yet: it starts on its own default.'
  if (tab.problem) return tab.problem
  return tab.fetched ? '' : 'Not fetched yet'
}
