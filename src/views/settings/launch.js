// Settings > Companion > Your own startup: the text boxes' lines to and from the lists the core
// keeps, and the plain sentences of "what a new session gets". Pure; the rules themselves (what is
// refused and why) live in the core (launch.rs).

// One argument per line, exactly as written; empty lines are no arguments.
export function parseArguments(text) {
  return String(text ?? '')
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line !== '')
}

export function argumentsText(list) {
  return (Array.isArray(list) ? list : []).join('\n')
}

// NAME=value per line, split at the first "=" (a value may hold more). A line with no "=" keeps
// its text as the name, so the core names it as refused instead of the page dropping it unseen.
export function parseVariables(text) {
  return String(text ?? '')
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line !== '')
    .map((line) => {
      const at = line.indexOf('=')
      return at < 0 ? [line, ''] : [line.slice(0, at).trim(), line.slice(at + 1).trim()]
    })
}

export function variablesText(list) {
  return (Array.isArray(list) ? list : []).map(([name, value]) => `${name}=${value}`).join('\n')
}

// A line with no "=" is a slip, not a variable set to nothing: said before the core is asked.
export function linesWithoutEquals(text) {
  return String(text ?? '')
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line !== '' && !line.includes('='))
}

export function sameLists(a, b) {
  return JSON.stringify(a ?? []) === JSON.stringify(b ?? [])
}

const MODE_NAMES = {
  bypassPermissions: 'no permission prompts (bypass)',
  acceptEdits: 'file edits accepted without asking',
  plan: 'plan mode',
  auto: 'auto mode',
  default: 'asks before each tool',
  dontAsk: 'never asks, refuses what is not allowed',
}

// One seat's permission line: what mode, and where it comes from.
export function modeLine(seat) {
  if (!seat) return ''
  const name = MODE_NAMES[seat.mode] ?? seat.mode
  if (seat.modeFrom === 'argument') return `${name}, from the arguments below`
  if (seat.modeFrom === 'personal') return `${name}, from your own Claude settings`
  return seat.personal ? "Claude Code's own default (your Claude settings name none)" : "Claude Code's own default (your Claude settings are not read here)"
}

// The arguments as one readable line: a token with a space is shown in quotes (shown only; each
// token is handed over whole).
export function argumentsLine(list) {
  const shown = (Array.isArray(list) ? list : []).map((token) => (/\s/.test(token) || token === '' ? `"${token}"` : token))
  return shown.length ? shown.join(' ') : 'none'
}

export function namesLine(list) {
  return Array.isArray(list) && list.length ? list.join(', ') : 'none'
}
