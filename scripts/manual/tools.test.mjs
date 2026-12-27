import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { places, practiceEnv, practiceSettings, safeRoot, touched, WINDOW_BROWSER_ARGS } from './tools.mjs'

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

  it("carries the window's own switches as the core writes them", () => {
    expect(readFileSync('src-tauri/src/settings.rs', 'utf8')).toContain(`WINDOW_BROWSER_ARGS: &str = "${WINDOW_BROWSER_ARGS}"`)
  })

  it('opens past the setup on the invented memory, whatever an earlier run kept', () => {
    const s = practiceSettings(at, { theme: 'apex-night', memoryFolder: 'D:\\somewhere', startWithWindows: true })
    expect(s).toMatchObject({ theme: 'apex-night', memoryFolder: at.memory, setupDone: true, startWithWindows: false, memberName: 'Rin' })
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
