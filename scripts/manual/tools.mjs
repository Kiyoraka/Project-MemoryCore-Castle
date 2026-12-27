// The pure parts of the manual's camera (stage.mjs): what the practice Castle may see of this computer,
// and how the member's own Castle is proven untouched. Tested in tools.test.mjs.
import { win32 } from 'node:path'

/** The practice Castle's own identity: its page data, its single instance and its key names stand apart by it. */
export const PRACTICE_ID = 'com.memorycore.castle.practice'
export const PRACTICE_SCHEME = 'memorycore-castle-practice'

/** The main window's own switches (WINDOW_BROWSER_ARGS in settings.rs): the variable wins over them, so they are carried. */
export const WINDOW_BROWSER_ARGS = '--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required'

// What Windows itself needs. Everything else stays behind, so no key kept in a variable reaches a picture.
const PASSED_ON = ['SystemRoot', 'windir', 'SystemDrive', 'ComSpec', 'PATHEXT', 'ProgramData', 'ProgramFiles', 'ProgramFiles(x86)', 'ProgramW6432', 'CommonProgramFiles', 'NUMBER_OF_PROCESSORS', 'PROCESSOR_ARCHITECTURE', 'PROCESSOR_IDENTIFIER', 'OS']

/** The practice Castle's folders, all under one `root`. */
export function places(root) {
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
  }
}

/** The variables the practice Castle starts with: its own home and folders, Windows' own programs, a debugging port. */
export function practiceEnv(own, at, port) {
  const names = new Map(Object.keys(own).map((k) => [k.toLowerCase(), k]))
  const env = {}
  for (const name of PASSED_ON) {
    const value = own[names.get(name.toLowerCase())]
    if (value) env[name] = value
  }
  const windows = env.SystemRoot ?? 'C:\\Windows'
  return {
    ...env,
    PATH: [win32.join(windows, 'System32'), windows, win32.join(windows, 'System32', 'Wbem'), win32.join(windows, 'System32', 'WindowsPowerShell', 'v1.0')].join(';'),
    USERNAME: 'Rin',
    USERPROFILE: at.home,
    HOME: at.home,
    APPDATA: at.roaming,
    LOCALAPPDATA: at.local,
    TEMP: at.temp,
    TMP: at.temp,
    CASTLE_CONFIG_DIR: at.settings,
    CASTLE_DB_HOME: at.database,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `${WINDOW_BROWSER_ARGS} --remote-debugging-port=${port} --remote-debugging-address=127.0.0.1`,
  }
}

/** The settings it opens with: past the setup, on the invented memory. What an earlier run changed stays. */
export function practiceSettings(at, kept = {}) {
  return { memberName: 'Rin', companionName: 'Lyra', startSessionOnLaunch: false, updateByItself: false, ...kept, memoryFolder: at.memory, setupDone: true, startWithWindows: false }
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
