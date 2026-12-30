// What the pages about reports say (reports.rs keeps and sends them). Pure, tested.

export const KINDS = [
  { id: 'problem', label: 'Problem', asks: 'What happened?', hint: 'The song stops when I open STUDIO.' },
  { id: 'idea', label: 'Idea', asks: 'What is your idea?', hint: 'Notes of my own, beside the diary.' },
  { id: 'question', label: 'Question', asks: 'What would you like to know?', hint: 'Can I use Castle on two computers?' },
]

// "" : not asked yet
export const MODES = [
  { value: 'ask', label: 'Ask me first' },
  { value: 'itself', label: 'By itself' },
  { value: 'never', label: 'Never' },
]

/** A report's state as one word or two, and its colour. */
export function stateOf(report) {
  if (!report?.number) return { word: 'Waiting', tone: 'wait' }
  const { is, version } = report.state ?? {}
  if (is === 'fixed') return { word: version ? `Fixed in ${version}` : 'Fixed in the next Castle', tone: 'good' }
  if (is === 'closed') return { word: 'Closed', tone: 'dim' }
  if (is === 'seen') return { word: 'Seen', tone: 'seen' }
  return { word: 'Sent', tone: 'dim' }
}

/** How many of them have something new for the member. */
export const freshCount = (reports) => (reports ?? []).filter((r) => r.fresh).length

/** "3 members met this", when it is more than the member alone. */
export function voicesLine(report) {
  const n = report?.voices ?? 0
  return n > 1 ? `${n} members met this` : ''
}

/** What to say once a report was sent or kept. */
export function sentLine(report) {
  if (!report?.number) return `Kept here, and it goes when it can. ${report?.problem ?? ''}`.trim()
  if (report.state?.is === 'fixed' && report.state.version && report.plusOne) return `This is mended in Castle ${report.state.version}. Update, and it is gone.`
  if (report.plusOne) return 'Someone told us already. Yours is counted with it.'
  return report.pictureLeft ? 'Sent. The picture could not go along: you can add it on GitHub.' : 'Sent. Thank you.'
}

/** Which of the three ways to ask fits the member's choice. */
export const askingOf = (mode) => ({ ask: 'card', itself: 'countdown', never: '' })[mode] ?? 'first'

/** What stands between the member and GitHub, or '' when nothing does. */
export function doorOf(account) {
  if (!account || account.name) return ''
  return account.program ? 'signin' : 'program'
}

/** The size a chosen picture is drawn at: whole, and at most `most` wide or high. */
export function fitted(width, height, most = 2200) {
  const k = Math.min(1, most / Math.max(width, height, 1))
  return { width: Math.max(1, Math.round(width * k)), height: Math.max(1, Math.round(height * k)) }
}
