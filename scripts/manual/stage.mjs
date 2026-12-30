// node scripts/manual/stage.mjs --build                     builds the practice Castle (a few minutes the first time)
// node scripts/manual/stage.mjs [--picture <file.webp>]     opens it, takes one picture of HOME, closes it
//   --keep-open   leaves it open until Ctrl+C    --fresh   begins again with a new practice memory
//   --database    gives the practice memory its database, with Castle's own setup, on a port of its own (once)
//   --install     installs Claude Code in the practice home, with Castle's own Install (once; the setup needs it)
//
// The manual's pictures are taken in a practice Castle, never in the member's own: a developer build with an
// identity, a home, a settings folder and a database folder of its own, and an invented memory (Rin and Lyra). It
// is given none of this computer's keys. The member's own settings, database and Windows' start-up entry are
// fingerprinted before and after, and any difference is said. Windows only.
import { spawn, spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:net'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { firstSettings, places, practiceEnv, practiceSettings, PRACTICE_ID, PRACTICE_SCHEME, safeRoot, touched } from './tools.mjs'

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..')
// `target\debug` at its end: Castle leaves Windows' own registry alone when it runs from there (roomalert.rs)
const TARGET = join(repo, 'src-tauri', 'target-stage', 'target')
const EXE = join(TARGET, 'debug', 'memorycore-castle.exe')
const wait = (ms) => new Promise((done) => setTimeout(done, ms))

/** The newest change to what the practice Castle is built from, in milliseconds. */
function newestSource() {
  const listed = spawnSync('git', ['ls-files', '-co', '--exclude-standard', 'src', 'src-tauri/src', 'src-tauri/resources', 'scriptorium/src', 'index.html', 'package-lock.json', 'src-tauri/Cargo.lock'], { cwd: repo, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 })
  return Math.max(...listed.stdout.split('\n').filter((f) => f && !/\.test\.js$/.test(f)).map((f) => statSync(join(repo, f), { throwIfNoEntry: false })?.mtimeMs ?? 0))
}

/** Whether Castle changed since the practice one was built, or it never was. */
export const old = () => !existsSync(EXE) || newestSource() > statSync(EXE).mtimeMs

export const defaultRoot = () => join(process.env.LOCALAPPDATA ?? '', 'CastlePractice')

export function build() {
  const conf = join(repo, 'src-tauri', 'target-stage', 'practice.conf.json')
  mkdirSync(dirname(conf), { recursive: true })
  writeFileSync(conf, JSON.stringify({ identifier: PRACTICE_ID }))
  const env = { ...process.env, CARGO_TARGET_DIR: TARGET, CASTLE_EDITION_ID: PRACTICE_ID, CASTLE_EDITION_SCHEME: PRACTICE_SCHEME }
  const ran = spawnSync('npx', ['tauri', 'build', '--debug', '--no-bundle', '--config', `"${conf}"`], { cwd: repo, env, stdio: 'inherit', shell: true })
  if (ran.status !== 0) throw new Error('The practice Castle could not be built.')
}

// ---------- the member's own Castle, never touched ----------

/** Names, sizes and times of everything in a folder, as one fingerprint. No file's words are read. */
function folderPrint(folder) {
  if (!existsSync(folder)) return 'none'
  const hash = createHash('sha256')
  // a helper of the member's own (WhatsApp's) may write its log at any moment, with their Castle closed too
  for (const name of readdirSync(folder, { recursive: true }).map(String).filter((n) => !n.endsWith('.log')).sort()) {
    try {
      const s = statSync(join(folder, name))
      hash.update(`${name}|${s.isDirectory() ? 'folder' : `${s.size}|${s.mtimeMs}`}\n`)
    } catch {
      hash.update(`${name}|gone\n`)
    }
  }
  return hash.digest('hex')
}

export function ownCastle() {
  const { APPDATA = '', LOCALAPPDATA = '' } = process.env
  const settings = join(APPDATA, 'com.memorycore.castle')
  const file = join(settings, 'settings.json')
  const reg = (key) => createHash('sha256').update(spawnSync('reg', ['query', key, '/s'], { encoding: 'utf8' }).stdout ?? '').digest('hex')
  return {
    'settings file': existsSync(file) ? createHash('sha256').update(readFileSync(file)).digest('hex') : 'none',
    'settings folder': folderPrint(settings),
    'database folder': folderPrint(join(LOCALAPPDATA, 'MemoryCore Castle', 'mariadb')),
    'page data folder': folderPrint(join(LOCALAPPDATA, 'com.memorycore.castle')),
    'start-up entry': reg('HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run'),
    'web address': reg('HKCU\\Software\\Classes\\memorycore-castle'),
  }
}

// ---------- the practice memory ----------

/** The tests' own invented memory under the names of the manual. Its fake keys stay behind. */
function seedMemory(folder) {
  cpSync(join(repo, 'src-tauri', 'tests', 'fixtures', 'memory-existing'), folder, { recursive: true, filter: (from) => !/[\\/]\.env$/.test(from) })
  // a few more pages and today's reminders, so HOME looks lived in
  const pages = join(repo, 'scripts', 'staging-diary')
  for (const name of readdirSync(pages).sort().slice(0, 4)) {
    const [date, title, ...page] = readFileSync(join(pages, name), 'utf8').replace(/\r/g, '').split('\n')
    const day = new Date(`${date}T12:00:00Z`).toLocaleDateString('en-US', { year: 'numeric', month: 'long', day: 'numeric', timeZone: 'UTC' })
    writeFileSync(join(folder, 'daily-diary', 'current', `${date}.md`), `# Daily Diary - ${day}\n\n## Session 1 - ${title}\n${page.join('\n').trim()}\n`)
  }
  writeFileSync(join(folder, 'main', 'reminders.md'), '# Reminders\n## Open\n- **Water the tomatoes**: before breakfast\n- **Finish the portfolio homepage**: the contact form is left\n- **Call Mum**: Sunday evening\n## Completed\n- **Buy a new notebook**: done\n')
  for (const name of readdirSync(folder, { recursive: true }).map(String)) {
    const file = join(folder, name)
    if (!/\.(md|json)$/.test(name) || !statSync(file).isFile()) continue
    writeFileSync(file, readFileSync(file, 'utf8').replaceAll('Nova', 'Lyra').replaceAll('Aiman', 'Rin'))
  }
}

export function prepare(root, fresh = false, first = false, posed = null) {
  if (!safeRoot(root)) throw new Error(`The practice Castle may not live in ${root}.`)
  const at = places(root, first)
  // never opened before: no settings, a memory as it was made
  if (first) for (const folder of [at.settings, at.memory]) rmSync(folder, { recursive: true, force: true })
  if (fresh) rmSync(at.root, { recursive: true, force: true })
  for (const folder of [at.home, at.roaming, at.local, at.temp, at.settings, at.database]) mkdirSync(folder, { recursive: true })
  if (!existsSync(at.memory)) seedMemory(at.memory)
  const file = join(at.settings, 'settings.json')
  // `posed`: how the camera wants HOME, the same every time, whatever was tried by hand before
  if (posed) for (const name of ['pets.json', 'problems.json']) rmSync(join(at.settings, name), { force: true })
  const kept = { ...(existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : {}), ...posed }
  writeFileSync(file, `${JSON.stringify(first ? firstSettings(at) : practiceSettings(at, kept), null, 2)}\n`)
  return at
}

// ---------- opening it, and its debugging port ----------

const freePort = () =>
  new Promise((done, fail) => {
    const s = createServer()
    s.once('error', fail)
    s.listen(0, '127.0.0.1', () => {
      const { port } = s.address()
      s.close(() => done(port))
    })
  })

/** One page's debugging line: `send(method, params)` answers with its result; `on(hear)` hears what it says by itself.
 *  A frame inside the page has a line of its own on it, named by its session. */
async function connect(url) {
  const socket = new WebSocket(url)
  await new Promise((done, fail) => {
    socket.onopen = done
    socket.onerror = () => fail(new Error('The debugging port did not take the connection.'))
  })
  let last = 0
  const waiting = new Map()
  const hearers = new Set()
  socket.onmessage = ({ data }) => {
    const said = JSON.parse(data)
    if (said.method) for (const hear of hearers) hear(said)
    const asked = waiting.get(said.id)
    if (!asked) return
    waiting.delete(said.id)
    if (said.error) asked.fail(new Error(said.error.message))
    else asked.done(said.result)
  }
  socket.onclose = () => {
    for (const { fail } of waiting.values()) fail(new Error('The practice Castle closed.'))
    waiting.clear()
  }
  const send = (method, params = {}, sessionId = undefined) =>
    new Promise((done, fail) => {
      waiting.set(++last, { done, fail })
      socket.send(JSON.stringify({ id: last, method, params, sessionId }))
    })
  const on = (hear) => (hearers.add(hear), () => hearers.delete(hear))
  const evaluate = async (expression, sessionId = undefined) => {
    const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }, sessionId)
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.exception?.value ?? r.exceptionDetails.text)
    return r.result.value
  }
  return { send, on, evaluate, close: () => socket.close() }
}

/** Where this computer keeps Git. */
function gitFolder() {
  const found = spawnSync('where.exe', ['git'], { encoding: 'utf8' }).stdout?.split(/\r?\n/)[0]?.trim()
  if (!found) throw new Error('This picture needs Git on this computer.')
  return dirname(found)
}

/** Opens the practice Castle (`git`: on a computer that has Git; `first`: one never opened before, on its setup); answers with its page and `stop`, which ends only what was started here. */
export async function open({ root = defaultRoot(), fresh = false, first = false, posed = null, git = false } = {}) {
  if (process.platform !== 'win32') throw new Error('The practice Castle runs on Windows only.')
  if (!existsSync(EXE)) throw new Error('Build it first: node scripts/manual/stage.mjs --build')
  // an old build would give pictures of a Castle that is no more
  if (old()) throw new Error('Castle changed since the practice one was built. Build it again: node scripts/manual/stage.mjs --build')
  const at = prepare(root, fresh, first, posed)
  const port = await freePort()
  const child = spawn(EXE, [], { cwd: at.home, env: practiceEnv(process.env, at, port, git ? gitFolder() : ''), stdio: 'ignore' })
  let ended = null
  let page = null
  child.once('exit', (code) => (ended = code ?? 0))
  const stop = async () => {
    // its database first, tidily: ended with the rest it would be mended at the next start
    if (ended === null && page) await Promise.race([page.evaluate("window.__TAURI_INTERNALS__.invoke('db_stop').then(() => 1, () => 0)").catch(() => 0), wait(15000)])
    page?.close()
    if (ended === null) spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'])
    for (let i = 0; i < 50 && ended === null; i++) await wait(100)
  }
  try {
    for (let i = 0; i < 120; i++) {
      if (ended !== null) throw new Error(`The practice Castle ended by itself (${ended}). Is another one open?`)
      const pages = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json(), () => [])
      const main = pages.find((p) => p.type === 'page' && /^https?:\/\/tauri\.localhost\/?/.test(p.url))
      if (main) {
        page = await connect(main.webSocketDebuggerUrl)
        return { at, port, page, stop }
      }
      await wait(250)
    }
    throw new Error('The debugging port did not open in 30 seconds.')
  } catch (reason) {
    await stop()
    throw reason
  }
}

/** The companion's own door (castle-memory) to the practice memory, while its Castle is open. Answers with what it said. */
export function door(at, args) {
  const ran = spawnSync(EXE, ['--memory', ...args, '--memory-folder', at.memory], { cwd: at.home, env: practiceEnv(process.env, at, 0), encoding: 'utf8', timeout: 30000 })
  return `${ran.stdout ?? ''}${ran.stderr ?? ''}`.trim()
}

/** Waits until HOME stands: the loading screen gone and nothing of it left. */
export async function ready(page, limit = 40000) {
  const until = Date.now() + limit
  while (Date.now() < until) {
    if (await page.evaluate("document.readyState === 'complete' && !document.querySelector('#castle-loader') && !!document.querySelector('.tab')").catch(() => false)) return
    await wait(300)
  }
  throw new Error('HOME did not stand in time.')
}

export async function picture(page, file, quality = 80) {
  const { data } = await page.send('Page.captureScreenshot', { format: 'webp', quality })
  mkdirSync(dirname(resolve(file)), { recursive: true })
  writeFileSync(file, Buffer.from(data, 'base64'))
  return Buffer.byteLength(data, 'base64')
}

// ---------- the command ----------

async function main(args) {
  const flag = (name) => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined)
  if (args.includes('--build')) return build()
  const before = ownCastle()
  const castle = await open({ root: flag('--root') ?? defaultRoot(), fresh: args.includes('--fresh') })
  try {
    await ready(castle.page)
    await wait(2500)
    if (args.includes('--database')) {
      const call = (name) => castle.page.evaluate(`window.__TAURI_INTERNALS__.invoke('${name}')`)
      await call('db_setup_all')
      await call('db_move_in')
      const { engine, keepRunning } = await call('db_status')
      console.log(`The practice memory lives in its own database now: ${engine.state} on port ${engine.port}${keepRunning ? '' : ', stopped with the practice Castle'}.`)
    }
    if (args.includes('--install')) {
      const said = await castle.page.evaluate("window.__TAURI_INTERNALS__.invoke('setup_install_cli', { cli: 'claude' }).then((c) => (c.installed ? 'Claude Code is installed in the practice home.' : 'Claude Code did not install.'), (why) => String(why))")
      console.log(said)
    }
    const file = flag('--picture')
    if (file) console.log(`${file}: ${Math.round((await picture(castle.page, file)) / 1024)} KB`)
    if (args.includes('--keep-open')) {
      console.log(`Open, with its debugging port at 127.0.0.1:${castle.port}. Ctrl+C closes it.`)
      await new Promise((done) => process.once('SIGINT', done))
    }
  } finally {
    await castle.stop()
  }
  const changed = touched(before, ownCastle())
  if (changed.length) throw new Error(`Your own Castle changed meanwhile: ${changed.join(', ')}. (It does so by itself while it is open.)`)
  console.log('Your own Castle is untouched: settings, database, page data, start-up entry and web address.')
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main(process.argv.slice(2)).then(
    () => process.exit(0),
    (reason) => {
      console.error(reason.message)
      process.exit(1)
    },
  )
}
