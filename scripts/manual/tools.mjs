// The pure parts of the manual's camera (stage.mjs, shoot.mjs): what the practice Castle may see of this computer,
// how the member's own Castle is proven untouched, what a picture may never show, when one is old, and the names of
// what is on a screen. Tested in tools.test.mjs.
import { createHash } from 'node:crypto'
import { win32 } from 'node:path'

/** The practice Castle's own identity: its page data, its single instance and its key names stand apart by it. */
export const PRACTICE_ID = 'com.memorycore.castle.practice'
export const PRACTICE_SCHEME = 'memorycore-castle-practice'

/** The main window's own switches (WINDOW_BROWSER_ARGS in settings.rs): the variable wins over them, so they are carried. */
export const WINDOW_BROWSER_ARGS = '--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required'

// What Windows itself needs. Everything else stays behind, so no key kept in a variable reaches a picture.
const PASSED_ON = ['SystemRoot', 'windir', 'SystemDrive', 'ComSpec', 'PATHEXT', 'ProgramData', 'ProgramFiles', 'ProgramFiles(x86)', 'ProgramW6432', 'CommonProgramFiles', 'NUMBER_OF_PROCESSORS', 'PROCESSOR_ARCHITECTURE', 'PROCESSOR_IDENTIFIER', 'OS']

/** The practice Castle's folders, all under one `root`; a first run (`first`) has a home and folders of its own, for the usual
 *  one's memory lives in its database by then. */
export function places(base, first = false) {
  const root = first ? win32.join(base, 'First') : base
  const home = win32.join(root, 'Rin')
  return {
    root,
    home,
    roaming: win32.join(home, 'AppData', 'Roaming'),
    local: win32.join(home, 'AppData', 'Local'),
    temp: win32.join(home, 'AppData', 'Local', 'Temp'),
    settings: win32.join(root, 'settings'),
    database: win32.join(root, 'database'),
    memory: win32.join(home, 'Lyra'),
    // where Install puts the companion's app; a first run does not find it yet, as on a new computer
    programs: first ? null : win32.join(home, 'AppData', 'Roaming', 'npm'),
  }
}

/** The variables the practice Castle starts with: its own home and folders, Windows' own programs, a debugging port, and
 *  Git's folder when a picture needs a computer that has Git (its settings and sign-ins stay the practice home's: none). */
export function practiceEnv(own, at, port, git = '') {
  const names = new Map(Object.keys(own).map((k) => [k.toLowerCase(), k]))
  const env = {}
  for (const name of PASSED_ON) {
    const value = own[names.get(name.toLowerCase())]
    if (value) env[name] = value
  }
  const windows = env.SystemRoot ?? 'C:\\Windows'
  return {
    ...env,
    PATH: [win32.join(windows, 'System32'), windows, win32.join(windows, 'System32', 'Wbem'), win32.join(windows, 'System32', 'WindowsPowerShell', 'v1.0'), at.programs, git].filter(Boolean).join(';'),
    USERNAME: 'Rin',
    USERPROFILE: at.home,
    HOME: at.home,
    APPDATA: at.roaming,
    LOCALAPPDATA: at.local,
    TEMP: at.temp,
    TMP: at.temp,
    CASTLE_CONFIG_DIR: at.settings,
    CASTLE_DB_HOME: at.database,
    // a throwaway repository, when reports are tried by hand; without it the practice Castle sends none (reports.rs)
    ...(own.CASTLE_REPORT_REPO ? { CASTLE_REPORT_REPO: own.CASTLE_REPORT_REPO, GH_CONFIG_DIR: win32.join(own.APPDATA ?? '', 'GitHub CLI') } : {}),
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `${WINDOW_BROWSER_ARGS} --remote-debugging-port=${port} --remote-debugging-address=127.0.0.1`,
  }
}

/** The rooms a new Castle waits to be asked for (ROOMS_OFF_AT_FIRST in settings.rs): the manual shows them all. */
export const ROOMS_ADDED = ['library', 'market', 'messaging', 'automations', 'calendar', 'finance', 'worldsmith', 'scriptorium', 'command']

/** The settings it opens with: past the setup, on the invented memory, every room added. What else an earlier run changed stays. */
export function practiceSettings(at, kept = {}) {
  return { memberName: 'Rin', companionName: 'Lyra', startSessionOnLaunch: false, updateByItself: false, ...kept, rooms: { ...kept.rooms, ...Object.fromEntries(ROOMS_ADDED.map((r) => [r, true])) }, memoryFolder: at.memory, setupDone: true, startWithWindows: false }
}

/** The names that differ between two fingerprints (`{ name: fingerprint }`), sorted; none when nothing was touched. */
export function touched(before, after) {
  return [...new Set([...Object.keys(before), ...Object.keys(after)])].filter((k) => before[k] !== after[k]).sort()
}

/** Whether a folder may be the practice Castle's: never one of a Castle's own, and never a drive or a home itself. */
export function safeRoot(root, own = process.env) {
  const plain = (p) => win32.normalize(p).replace(/\\+$/, '').toLowerCase()
  const at = plain(root)
  if (!win32.isAbsolute(root) || at.split('\\').length < 3) return false
  const homes = [own.USERPROFILE, own.APPDATA, own.LOCALAPPDATA].filter(Boolean).map(plain)
  if (homes.some((h) => h === at || h.startsWith(`${at}\\`))) return false
  return !/\\(com\.memorycore\.castle[^\\]*|memorycore castle[^\\]*)(\\|$)/.test(at)
}

/** The settings of a Castle opened for the first time: nothing chosen but the folder, which Windows' own window asks for. */
export function firstSettings(at) {
  return { memoryFolder: at.memory, setupDone: false, startWithWindows: false }
}

// ---------- what a picture may never show ----------

/** The home the pictures show in place of the practice Castle's real folder. */
export const SHOWN_HOME = 'C:\\Users\\Rin'

const SHAPES = [
  ['an email address', /(?<![\p{L}\p{N}._%+-])(?!you@gmail\.com\b)[\p{L}\p{N}._%+-]+@(?!example\.(?:com|org|net)\b)[\p{L}\p{N}-]+(?:\.[\p{L}\p{N}-]+)+/giu],
  ['a key', /\b(?:sk-[\w-]{8,}|gh[pousr]_\w{16,}|github_pat_\w{16,}|AIza[\w-]{20,}|AKIA[A-Z0-9]{12,}|xox[abprs]-[\w-]{8,}|eyJ[\w-]{10,}\.[\w-]{10,})/g],
  ['a private key', /-----BEGIN [A-Z ]*PRIVATE KEY-----/g],
  ["a person's folder", /[a-z]:[\\/]+users[\\/]+(?!rin\b|public\b|\.{3}[\\/])[^\\/\s"'<>|]+/gi],
]

/** What in a page's words is private: `[{ what, line }]`, the line it stands on named. `own` holds this computer's own
 *  words (a name, an address, a computer), read when the camera starts and never written down. */
export function privateIn(text, own = []) {
  const found = []
  const words = own.map((w) => w.trim().toLowerCase()).filter((w) => w.length >= 4)
  for (const line of String(text).split('\n')) {
    for (const [what, shape] of SHAPES) if (line.match(shape)) found.push({ what, line: line.trim() })
    const low = line.toLowerCase()
    if (words.some((w) => low.includes(w))) found.push({ what: "this computer's own words", line: line.trim() })
  }
  return found
}

// ---------- the list of pictures, and when one is old ----------

const STEPS = ['room', 'settings', 'click', 'hover', 'type', 'key', 'wait', 'ask', 'receipt', 'reports', 'dream', 'song']

/** What is wrong with docs/manual/shots.json, in words; none when it can be shot. */
export function shotProblems({ shots } = {}) {
  if (!Array.isArray(shots)) return ['shots.json holds no list of shots.']
  const problems = []
  const seen = new Set()
  for (const s of shots) {
    const name = s?.id ?? '(no id)'
    if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(s?.id ?? '')) problems.push(`${name}: an id is small letters, digits and -.`)
    if (seen.has(s?.id)) problems.push(`${name}: named twice.`)
    seen.add(s?.id)
    if (!s?.screen?.length) problems.push(`${name}: name the files that draw it (screen).`)
    for (const step of s?.steps ?? []) {
      const does = Object.keys(step)
      if (does.length !== 1 || !STEPS.includes(does[0])) problems.push(`${name}: a step is one of ${STEPS.join(', ')}.`)
    }
    if (s?.castle && !['first', 'git'].includes(s.castle)) problems.push(`${name}: castle is "first", "git", or left out.`)
    for (const m of s?.marks ?? []) if (!m.at || !m.n) problems.push(`${name}: a mark needs at and n.`)
  }
  return problems
}

/** A picture's screen as one fingerprint: how it is reached, and the files that draw it. `read(file)` answers null for one that is gone. */
export function screenPrint(shot, read) {
  const hash = createHash('sha256').update(JSON.stringify(shot))
  for (const file of [...shot.screen].sort()) hash.update(`\n${file}\n${(read(file) ?? 'gone').replace(/\r\n/g, '\n')}`)
  return hash.digest('hex').slice(0, 16)
}

/** The ids whose screen changed since they were shot, or that were never shot. */
export function oldShots(shots, lock, read) {
  return shots.filter((s) => lock[s.id] !== screenPrint(s, read)).map((s) => s.id)
}

// ---------- the names of what is on a screen ----------

const A_DAY = /^(mon|tues|wednes|thurs|fri|satur|sun)day\b.*\d/i
const escaped = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

/** The names on a screen as the manual must say them: each once, sorted; a name made of the practice memory's own
 *  words (`data`) is no feature, nor is a day, a count or a bare sign. What is said of each room and card alike
 *  (`each`, their names) is one name: "Pin … to the top bar". */
export function featureNames(raw, data = [], each = []) {
  const theirs = data.map((d) => d.toLowerCase())
  const one = each.length ? new RegExp(`(?<![\\p{L}\\p{N}])(?:${[...each].sort((a, b) => b.length - a.length).map(escaped).join('|')})(?![\\p{L}\\p{N}])`, 'gu') : null
  const names = raw
    .map((n) => String(n).replace(/\s+/g, ' ').trim())
    .filter((n) => !A_DAY.test(n))
    .map((n) => (one ? n.replace(one, (found) => (found === n ? found : '…')) : n))
    // the signs before and after a name, and what it counts
    .map((n) => n.replace(/:\s*\d.*$/, '').replace(/\s*[(·]?\s*\d+\s*\)?$/, '').replace(/^[^\p{L}\p{N}…]+|[^\p{L}\p{N}….)?!'"]+$/gu, '').trim())
    .filter((n) => n.length <= 60 && /\p{L}{2}/u.test(n) && !theirs.some((d) => n.toLowerCase().includes(d)))
  return [...new Set(names)].sort((a, b) => a.localeCompare(b, 'en'))
}
