// The Attach game picker's pure parts (WORLDSMITH; the Keep's S-1128-16 and S-1128-22, his pick
// attach-game-1): the helper's rows read with their refusal and their online warning, the tabs, the
// search, the arguments of an attach and the companion's one PICK line.

/** The warning's words, exactly the Keep's (the Castle is public: nothing softer). */
export const ONLINE_WORDS = 'This game is talking to the internet. If it is a single-player game that only checks in or saves to the cloud, go ahead. Never use this while playing online with other people.'

// programs that are never a game: the Castle itself, Windows' own and the usual tools
// platform: windows-only - names to leave out of the picker, never run; on macOS none of them appears
const NOT_GAMES = new Set(['memorycore-castle.exe', 'explorer.exe', 'taskmgr.exe', 'cmd.exe', 'powershell.exe', 'pwsh.exe', 'windowsterminal.exe', 'conhost.exe', 'code.exe', 'notepad.exe', 'searchhost.exe', 'applicationframehost.exe', 'systemsettings.exe', 'textinputhost.exe', 'shellexperiencehost.exe', 'startmenuexperiencehost.exe', 'alice-keep.exe'])

/**
 * The helper's `games` or `processes` answer as rows: { pid, exe, title, stamp, refused, reason,
 * warning, remembered (a game Castle has numbers for), saidYes (the member said yes to its warning) }.
 */
export function readRows(answer, key = 'games', remembered = [], onlineOk = []) {
  const known = new Set((remembered ?? []).map((g) => String(g.exe ?? '').toLowerCase()))
  const yes = new Set((onlineOk ?? []).map((e) => String(e).toLowerCase()))
  return (answer?.[key] ?? [])
    .map((g) => {
      const exe = String(g.exe ?? '')
      return {
        pid: Number(g.pid),
        exe,
        title: String(g.title || exe || ''),
        stamp: String(g.stamp ?? ''),
        refused: Boolean(g.refused),
        reason: String(g.reason ?? ''),
        warning: g.refused ? '' : String(g.warning ?? ''),
        remembered: known.has(exe.toLowerCase()),
        saidYes: yes.has(exe.toLowerCase()),
      }
    })
    .filter((r) => Number.isFinite(r.pid) && r.pid > 0)
}

const order = (a, b) => Number(a.refused) - Number(b.refused) || Number(b.remembered || b.saidYes) - Number(a.remembered || a.saidYes) || a.title.localeCompare(b.title)

/** Applications: the likely games - not refused, not the Castle or a tool - remembered ones first. */
export function applications(rows) {
  return rows.filter((r) => !r.refused && !NOT_GAMES.has(r.exe.toLowerCase())).sort(order)
}

/** Windows (or Processes): every row, refused ones last and greyed by the page. */
export function everyRow(rows) {
  return [...rows].sort(order)
}

/** The rows whose title or exe holds every word typed. */
export function searchRows(rows, query) {
  const words = String(query ?? '').toLowerCase().split(/\s+/).filter(Boolean)
  return words.length ? rows.filter((r) => words.every((w) => `${r.title} ${r.exe}`.toLowerCase().includes(w))) : rows
}

/** Whether attaching this row needs the member's yes first (a warning not yet said yes to). */
export function needsYes(row) {
  return !!row && !row.refused && !!row.warning && !row.saidYes
}

/**
 * The attach call's arguments: the pid, and `--online-ok` only for a warned game the member said yes
 * to (now, or before) - never for a refused one; null when it may not be attached.
 */
export function attachArgs(row, confirmed = false) {
  if (!row || row.refused) return null
  if (!row.warning) return [String(row.pid)]
  if (!(confirmed || row.saidYes)) return null
  return [String(row.pid), '--online-ok']
}

/** A list of remembered yeses with one exe added or taken away (lower case, once). */
export function withYes(list = [], exe, yes) {
  const e = String(exe ?? '').trim().toLowerCase()
  const rest = (list ?? []).map((x) => String(x).toLowerCase()).filter((x) => x !== e)
  return yes && e ? [...rest, e] : rest
}

/** The companion's answer to `choose game`, read from the session's text: { pid | null, why } or null. */
export function pickLine(text) {
  // the terminal's colours and cursor moves are left out before reading
  const plain = String(text ?? '').replace(/\x1b\[[0-9;?]*[A-Za-z]/g, '').replace(/\x1b\][^\x07]*\x07/g, '')
  const all = [...plain.matchAll(/PICK\s+(\d+|none)\s+-\s+([^\r\n]+)/g)]
  const m = all.at(-1)
  if (!m) return null
  return { pid: m[1] === 'none' ? null : Number(m[1]), why: m[2].trim().slice(0, 200) }
}
