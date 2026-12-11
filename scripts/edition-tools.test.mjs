import { existsSync, readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { BRAND_FILE, KNOWN_ROOMS, brandProblem, checkDoor, checkEdition, defaultEditionTheme, doorFile, editionDownloadUrl, editionEnv, editionOverlay, editionThemeId, feedUrl, devSettings, tryConfig, tryEnv, tryFeatures } from './edition-tools.mjs'

const demo = {
  slug: 'demo',
  productName: 'MemoryCore Castle Demo',
  identifier: 'com.memorycore.castle.demo',
  urlScheme: 'memorycore-castle-demo',
  colors: { primary: '#1d2433', accent: '#c9a24b' },
}

describe('a client edition', () => {
  it('is checked before anything is built, every problem named', () => {
    expect(checkEdition(demo).slug).toBe('demo')
    expect(() => checkEdition({ ...demo, slug: 'A' })).toThrow(/slug/)
    expect(() => checkEdition({ ...demo, identifier: 'com.memorycore.castle' })).toThrow(/public Castle/)
    expect(() => checkEdition({ ...demo, urlScheme: 'memorycore-castle' })).toThrow(/public Castle/)
    expect(() => checkEdition({ ...demo, colors: { primary: 'red' } })).toThrow(/colors.primary/)
    const both = (() => { try { checkEdition({ slug: 'x', productName: ' ' }) } catch (e) { return e.message } })()
    expect(both).toMatch(/slug/)
    expect(both).toMatch(/productName/)
    expect(checkEdition({ ...demo, colors: undefined }).colors).toEqual({ primary: null, accent: null })
  })

  it('carries its values to edition.rs and reads its own feed', () => {
    const feed = feedUrl('demo')
    expect(feed).toBe('https://www.afifmaahi-portfolio.com/api/public/castle/editions/demo/latest.json')
    expect(editionEnv(checkEdition(demo), feed)).toEqual({
      CASTLE_EDITION_SLUG: 'demo',
      CASTLE_EDITION_NAME: 'MemoryCore Castle Demo',
      CASTLE_EDITION_ID: 'com.memorycore.castle.demo',
      CASTLE_EDITION_SCHEME: 'memorycore-castle-demo',
      CASTLE_EDITION_FEED: feed,
      CASTLE_EDITION_COLOURS: '#1d2433,#c9a24b',
    })
  })

  it('builds over the real config with its own name, window, icons and feed', () => {
    const base = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url), 'utf8'))
    const official = JSON.parse(readFileSync(new URL('../src-tauri/tauri.official.conf.json', import.meta.url), 'utf8'))
    const o = editionOverlay(checkEdition(demo), { base, official, feed: 'https://f/latest.json', icons: ['icons-edition/icon.ico'] })
    expect(o.productName).toBe('MemoryCore Castle Demo')
    expect(o.identifier).toBe('com.memorycore.castle.demo')
    expect(o.mainBinaryName).toBe('memorycore-castle-demo')
    const main = o.app.windows.find((w) => w.label === 'main')
    expect(main.title).toBe('MemoryCore Castle Demo')
    expect(main.width).toBe(base.app.windows[0].width)
    expect(main.additionalBrowserArgs).toBe(base.app.windows[0].additionalBrowserArgs)
    expect(o.bundle.createUpdaterArtifacts).toBe(true)
    expect(o.bundle.icon).toEqual(['icons-edition/icon.ico'])
    // its installer takes the public Castle's place; the public Castle's own installer never does
    expect(o.bundle.windows.nsis.installerHooks).toBe('windows/edition-takeover.nsh')
    expect(existsSync(new URL('../src-tauri/windows/edition-takeover.nsh', import.meta.url))).toBe(true)
    expect(JSON.stringify(official)).not.toContain('installerHooks')
    expect(JSON.stringify(base)).not.toContain('installerHooks')
    expect(o.plugins.updater.pubkey).toBe(official.plugins.updater.pubkey)
    expect(o.plugins.updater.endpoints).toEqual(['https://f/latest.json'])
    expect(o.plugins.updater.windows.installMode).toBe('passive')
  })

  it('downloads from its own folder over https only', () => {
    expect(editionDownloadUrl('https://space.example/castle-editions/demo/', 'MemoryCore-Castle-Demo_0.11.0_x64-setup.exe')).toBe('https://space.example/castle-editions/demo/MemoryCore-Castle-Demo_0.11.0_x64-setup.exe')
    expect(() => editionDownloadUrl('http://x', 'a.exe')).toThrow()
  })

  it('brings its own themes as edition- folders, with the default the build names', () => {
    expect(editionThemeId('observatory')).toBe('edition-observatory')
    expect(editionThemeId('Bad Name')).toBeNull()
    expect(defaultEditionTheme(['superbike', 'observatory', 'sky-islands'])).toBe('edition-observatory')
    expect(defaultEditionTheme(['superbike', 'observatory'], 'superbike')).toBe('edition-superbike')
    expect(() => defaultEditionTheme(['observatory'], 'nowhere')).toThrow(/not among/)
    expect(defaultEditionTheme([])).toBeNull()
    expect(editionEnv(checkEdition(demo), feedUrl('demo'), 'edition-observatory').VITE_CASTLE_EDITION_THEME).toBe('edition-observatory')
    expect('VITE_CASTLE_EDITION_THEME' in editionEnv(checkEdition(demo), feedUrl('demo'))).toBe(false)
  })

  it('is tried in a developer build with its features, its own names and its own Rust folder', () => {
    expect(tryFeatures(' Theme, library,,rider-caster, bad name!, library')).toEqual(['theme', 'library', 'rider-caster'])
    expect(tryFeatures('')).toEqual(['theme', 'library', 'scriptorium', 'diary'])
    const e = checkEdition(demo)
    const env = tryEnv(e, feedUrl('demo'), 'edition-observatory', ['theme', 'library'])
    expect(env.CASTLE_EDITION_PREVIEW).toBe('theme,library')
    expect(env.CASTLE_EDITION_ID).toBe('com.memorycore.castle.demo')
    expect(env.VITE_CASTLE_EDITION_THEME).toBe('edition-observatory')
    expect(env.CARGO_TARGET_DIR).toBe('target-try')
    expect(env.CASTLE_TRY_PACKS).toBe('')
    expect(tryEnv(e, feedUrl('demo'), '', ['theme'], ['C:/p/dist', 'D:/q']).CASTLE_TRY_PACKS).toBe('C:/p/dist;D:/q')
    const base = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url), 'utf8'))
    const c = tryConfig(e, base, 'http://localhost:5174/')
    expect(c.identifier).toBe('com.memorycore.castle.demo')
    expect(c.build.devUrl).toBe('http://localhost:5174/')
    expect(c.app.windows.find((w) => w.label === 'main').title).toBe('MemoryCore Castle Demo')
  })

  it('lets the developer walk straight in, borrowing only what the edition lacks', () => {
    const own = { memoryFolder: 'D:/Castle Test', cli: 'codex', companionName: 'Lyra', memberName: 'Rin', setupDone: true, theme: 'crystal', keys: { openai: 'sk-x' } }
    const fresh = devSettings(own, { setupDone: false, memoryFolder: null, cli: 'claude' })
    expect(fresh).toEqual({ setupDone: true, memoryFolder: 'D:/Castle Test', cli: 'claude', companionName: 'Lyra', memberName: 'Rin' })
    expect('keys' in fresh || 'theme' in fresh).toBe(false)
    expect(devSettings(own, { memoryFolder: 'E:/Izwan', companionName: 'Iris' })).toMatchObject({ memoryFolder: 'E:/Izwan', companionName: 'Iris', setupDone: true })
    expect(devSettings({}, {})).toEqual({})
    const before = JSON.stringify(own)
    devSettings(own, {})
    expect(JSON.stringify(own)).toBe(before)
  })
})

describe('an edition with its own database', () => {
  const door = { host: 'db-mysql-sgp1-12345-do-user-1-0.k.db.ondigitalocean.com', port: 25060, name: 'edition' }

  it('keeps its door beside the definition, where the Keep never writes', () => {
    expect(doorFile('editions.local/demo.json')).toBe('editions.local/demo.door.json')
    expect(doorFile('C:\\x\\demo.JSON')).toBe('C:\\x\\demo.door.json')
  })

  it('takes a host, a port and a database name, and nothing else', () => {
    expect(checkDoor(door)).toEqual({ ...door, ca: null, tls: true, rooms: null })
    expect(checkDoor({ ...door, host: 'DB.Example.COM', port: '3306' })).toEqual({ host: 'db.example.com', port: 3306, name: 'edition', ca: null, tls: true, rooms: null })
    const pem = '-----BEGIN CERTIFICATE-----\nMIIEQTCCAqmgAwIBAgIUQ0FfAkE=\n-----END CERTIFICATE-----\n'
    expect(checkDoor({ ...door, ca: pem }).ca).toBe(pem.trim())
    expect(() => checkDoor({ ...door, ca: 'not a certificate' })).toThrow(/ca: the PEM text/)
    expect(() => checkDoor({ ...door, password: 'x' })).toThrow(/only host, port, name, ca, tls and rooms/)
    expect(() => checkDoor({ ...door, user: 'doadmin' })).toThrow(/not user/)
    expect(() => checkDoor({ host: 'bad host', port: 0, name: 'a-b' })).toThrow(/host:[\s\S]*port:[\s\S]*name:/)
  })

  it('may name only the rooms the edition ships, always with HOME', () => {
    expect(checkDoor({ rooms: ['chat', 'company', 'chat'] })).toEqual({ host: null, port: null, name: null, ca: null, tls: null, rooms: ['home', 'chat', 'company'] })
    expect(() => checkDoor({ rooms: ['chat', 'casino'] })).toThrow(/not Castle's rooms \(casino\)/)
    expect(() => checkDoor({ rooms: [] })).toThrow(/rooms: a list/)
    expect(() => checkDoor({})).toThrow(/names nothing/)
    expect(() => checkDoor({ ca: 'x' })).toThrow(/belong with a host/)
    const env = editionEnv(checkEdition(demo), feedUrl('demo'), '', checkDoor({ rooms: ['chat', 'scriptorium'] }))
    expect(env.CASTLE_EDITION_ROOMS).toBe('home,chat,scriptorium')
    expect('CASTLE_EDITION_DB_HOST' in env).toBe(false)
  })

  it('goes without TLS only for a database on this PC', () => {
    const local = checkDoor({ host: 'localhost', port: 3306, name: 'demo_db', tls: false })
    expect(local.tls).toBe(false)
    expect(editionEnv(checkEdition(demo), feedUrl('demo'), '', local).CASTLE_EDITION_DB_TLS).toBe('0')
    expect(() => checkDoor({ ...door, tls: false })).toThrow(/only a database on this PC/)
    expect('CASTLE_EDITION_DB_TLS' in editionEnv(checkEdition(demo), feedUrl('demo'), '', checkDoor(door))).toBe(false)
  })

  it('knows the same rooms as the core', () => {
    const settings = readFileSync('src-tauri/src/settings.rs', 'utf8')
    const core = JSON.parse(settings.match(/pub const ROOMS: \[&str; \d+\] = (\[[^\]]*\]);/)[1])
    expect(KNOWN_ROOMS.filter((r) => !['home', 'company'].includes(r)).sort()).toEqual([...core].sort())
  })

  it('passes the door to the build only when there is one', () => {
    const env = editionEnv(checkEdition(demo), feedUrl('demo'), '', checkDoor(door))
    expect(env.CASTLE_EDITION_DB_HOST).toBe(door.host)
    expect(env.CASTLE_EDITION_DB_PORT).toBe('25060')
    expect(env.CASTLE_EDITION_DB_NAME).toBe('edition')
    const plain = editionEnv(checkEdition(demo), feedUrl('demo'))
    expect(Object.keys(plain).some((k) => k.startsWith('CASTLE_EDITION_DB_'))).toBe(false)
    expect(tryEnv(checkEdition(demo), feedUrl('demo'), '', ['theme'], [], checkDoor(door)).CASTLE_EDITION_DB_NAME).toBe('edition')
    // its people sign in for real: no preview walks past its gate
    expect('CASTLE_EDITION_PREVIEW' in tryEnv(checkEdition(demo), feedUrl('demo'), '', ['theme'], [], checkDoor(door))).toBe(false)
    expect('CASTLE_EDITION_DB_CA' in env).toBe(false)
    const pem = '-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----'
    expect(editionEnv(checkEdition(demo), feedUrl('demo'), '', checkDoor({ ...door, ca: pem })).CASTLE_EDITION_DB_CA).toBe(pem)
  })
})

describe('the wordmark', () => {
  it('is a .png that is there, copied to one place the build ignores', () => {
    expect(BRAND_FILE).toBe('src/brand/edition-wordmark.png')
    expect(brandProblem('C:/brand/wordmark.png', true)).toBe('')
    expect(brandProblem('C:/brand/WORDMARK.PNG', true)).toBe('')
    expect(brandProblem('C:/brand/wordmark.svg', true)).toMatch(/not a \.png/)
    expect(brandProblem('C:/brand/wordmark.png', false)).toMatch(/no wordmark/)
    expect(brandProblem(undefined, false)).toMatch(/needs a picture/)
  })
})
