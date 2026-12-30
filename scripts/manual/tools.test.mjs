import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { featureNames, firstSettings, oldShots, places, practiceEnv, practiceSettings, privateIn, ROOMS_ADDED, safeRoot, screenPrint, shotProblems, touched, WINDOW_BROWSER_ARGS } from './tools.mjs'

const at = places('C:\\Users\\Sam\\AppData\\Local\\CastlePractice')
const own = { SYSTEMROOT: 'C:\\Windows', USERPROFILE: 'C:\\Users\\Sam', APPDATA: 'C:\\Users\\Sam\\AppData\\Roaming', LOCALAPPDATA: 'C:\\Users\\Sam\\AppData\\Local', PATH: 'C:\\Users\\Sam\\bin', OPENAI_API_KEY: 'sk-made-up', USERNAME: 'Sam' }

describe('the practice Castle', () => {
  it('sees its own folders and none of the member, their programs or their keys', () => {
    const env = practiceEnv(own, at, 9333)
    const root = at.root.toLowerCase()
    for (const name of ['USERPROFILE', 'HOME', 'APPDATA', 'LOCALAPPDATA', 'TEMP', 'TMP', 'CASTLE_CONFIG_DIR', 'CASTLE_DB_HOME']) expect(env[name].toLowerCase().startsWith(root), name).toBe(true)
    expect(env.SystemRoot).toBe('C:\\Windows')
    expect(JSON.stringify(env)).not.toMatch(/sk-made-up|Sam\\\\bin|OPENAI/)
    expect(env.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS).toContain('--remote-debugging-port=9333')
  })

  it('has Git only for a picture that needs it, and never its owner\'s settings', () => {
    expect(practiceEnv(own, at, 9333).PATH).not.toMatch(/Git/)
    const env = practiceEnv(own, at, 9333, 'C:\\Program Files\\Git\\cmd')
    expect(env.PATH.split(';').at(-1)).toBe('C:\\Program Files\\Git\\cmd')
    expect(env).toMatchObject({ HOME: at.home, USERPROFILE: at.home, APPDATA: at.roaming })
  })

  it("carries the window's own switches as the core writes them", () => {
    expect(readFileSync('src-tauri/src/settings.rs', 'utf8')).toContain(`WINDOW_BROWSER_ARGS: &str = "${WINDOW_BROWSER_ARGS}"`)
  })

  it('opens past the setup on the invented memory, whatever an earlier run kept', () => {
    const s = practiceSettings(at, { theme: 'apex-night', memoryFolder: 'D:\\somewhere', startWithWindows: true })
    expect(s).toMatchObject({ theme: 'apex-night', memoryFolder: at.memory, setupDone: true, startWithWindows: false, memberName: 'Rin' })
  })

  it('can open as a Castle never opened before', () => {
    expect(firstSettings(at)).toEqual({ memoryFolder: at.memory, setupDone: false, startWithWindows: false })
    const first = places(at.root, true)
    for (const folder of ['home', 'settings', 'database', 'memory']) expect(first[folder].startsWith(`${at.root}\\First\\`) && first[folder] !== at[folder], folder).toBe(true)
  })

  it('has every room added, the ones the core leaves out at first among them', () => {
    const core = readFileSync('src-tauri/src/settings.rs', 'utf8').match(/ROOMS_OFF_AT_FIRST: \[&str; \d+\] = \[([^\]]+)\]/)[1]
    expect(core.match(/[a-z]+/g)).toEqual(ROOMS_ADDED)
    expect(practiceSettings(at, { rooms: { calendar: false, story: false } }).rooms).toMatchObject({ calendar: true, story: false })
  })

  it("never lives in a Castle's own folder, a home or a drive", () => {
    expect(safeRoot(at.root, own)).toBe(true)
    for (const bad of ['C:\\', 'C:\\Users', own.USERPROFILE, own.LOCALAPPDATA, `${own.APPDATA}\\com.memorycore.castle`, `${own.LOCALAPPDATA}\\MemoryCore Castle\\mariadb`, 'practice']) expect(safeRoot(bad, own), bad).toBe(false)
  })

  it('names what was touched between two fingerprints', () => {
    expect(touched({ settings: 'a', database: 'b' }, { settings: 'a', database: 'b' })).toEqual([])
    expect(touched({ settings: 'a', database: 'b' }, { settings: 'c', database: 'b', startup: 'x' })).toEqual(['settings', 'startup'])
  })
})

describe('what a picture may never show', () => {
  // made up, and put together here so that no scanner takes them for real ones
  const key = ['sk', 'madeup0123456789'].join('-')

  it('names an email, a key and a real person\'s folder, with the line each stands on', () => {
    const page = `Hello Rin\nWrite to sam.lee@mail.test\nKey ${key}\nC:\\Users\\Sam\\notes`
    expect(privateIn(page)).toEqual([
      { what: 'an email address', line: 'Write to sam.lee@mail.test' },
      { what: 'a key', line: `Key ${key}` },
      { what: "a person's folder", line: 'C:\\Users\\Sam\\notes' },
    ])
  })

  it('lets the invented member, their folder and example addresses through', () => {
    expect(privateIn('C:\\Users\\Rin\\Lyra\nrin@example.com\nyou@gmail.com\nMEMORYCORE v0.17.0 @ 19:17')).toEqual([])
    // an example written with dots names nobody; a real folder after dots of its own still does
    expect(privateIn('or a path: C:\\Users\\...\\melody.mp3')).toEqual([])
    expect(privateIn('C:\\Users\\...sam\\notes')).toHaveLength(1)
  })

  it("finds this computer's own words anywhere in a line, and never one too short to mean anything", () => {
    expect(privateIn('Disk TEST-BOX is full', ['test-box'])).toHaveLength(1)
    expect(privateIn('It is on', ['on', ''])).toEqual([])
  })
})

describe('the list of pictures', () => {
  const shot = { id: 'apps-1', steps: [{ room: 'launcher' }], marks: [{ at: '#launcher-search', n: 1 }], screen: ['b.vue', 'a.vue'] }

  it('says what is wrong with a shot', () => {
    expect(shotProblems({ shots: [shot] })).toEqual([])
    const bad = { id: 'Apps 1', castle: 'other', steps: [{ jump: 1 }], marks: [{ n: 1 }] }
    expect(shotProblems({ shots: [shot, shot, bad] })).toHaveLength(6)
    expect(shotProblems({})).toHaveLength(1)
  })

  it('takes a picture for old when its screen or its steps changed, not when a line end did', () => {
    const files = { 'a.vue': 'one\n', 'b.vue': 'two\n' }
    const read = (f) => files[f] ?? null
    const lock = { 'apps-1': screenPrint(shot, read) }
    expect(oldShots([shot], lock, read)).toEqual([])
    expect(oldShots([shot], lock, (f) => files[f].replace('\n', '\r\n'))).toEqual([])
    expect(oldShots([shot], lock, (f) => (f === 'a.vue' ? 'changed\n' : files[f]))).toEqual(['apps-1'])
    expect(oldShots([shot], lock, () => null)).toEqual(['apps-1'])
    expect(oldShots([{ ...shot, steps: [] }], lock, read)).toEqual(['apps-1'])
    expect(oldShots([shot], {}, read)).toEqual(['apps-1'])
  })
})

describe('the names on a screen', () => {
  it('keeps each name once and leaves counts, signs and the memory\'s own words out', () => {
    expect(featureNames(['Wake Lyra', ' Add ', 'Add', '×', '42', 'Inbox (3)', 'Open Portfolio site', 'x'.repeat(61)], ['Portfolio site'])).toEqual(['Add', 'Inbox', 'Wake Lyra'])
    expect(featureNames(['Friday 11 Dec', 'SERVERS: 9 live ▾', '+ New project', 'Settings ▾', 'Choose…', 'Free disk space…'])).toEqual(['Choose…', 'Free disk space…', 'New project', 'SERVERS', 'Settings'])
  })

  it('says once what is said of every room or card alike', () => {
    expect(featureNames(['Pin BROWSER to the top bar', 'Pin MY PROFILE to the top bar', 'Calendar wider', 'Clock wider', 'CHAT', 'B BROWSER', 'Clockwise'], [], ['BROWSER', 'PROFILE', 'MY PROFILE', 'CHAT', 'Calendar', 'Clock'])).toEqual(['… wider', 'CHAT', 'Clockwise', 'Pin … to the top bar'])
  })
})
