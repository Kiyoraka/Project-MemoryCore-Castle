// node scripts/edition-try.mjs <edition.json> [--themes <folder> [--theme <name>]] [--brand <wordmark.png>] [--company <folder>] [--features a,b,c] [--dev] [--pack <folder>]...
//
// Tries a client edition in a developer build before it is built for real (his word, Dec 5 2026: "I
// need to test the izwan so when i gate to him, it has no problem"). It runs the dev Castle as that
// edition: its own name, settings folder, data folder and keyring (edition.rs), so it sits beside the
// member's own Castle and never touches its memory or settings; its rooms come from --features
// (entitlement.rs CASTLE_EDITION_PREVIEW, honoured only by a developer build), so no Portfolio account
// is needed. The edition's themes are copied in while it runs and taken out when it ends - tauri runs as
// a child process, so this script outlives it and always cleans up, and any edition- folder an earlier
// run left behind is taken out first; --brand's wordmark (src/brand/edition-wordmark.png) goes the same
// way. Its Rust is built in its own folder (src-tauri/target-try), so the public dev build is not
// rebuilt each time. --dev walks straight in: the edition's own settings borrow
// the developer's Castle's memory folder, companion app and names, and its setup is skipped (devSettings).
import { spawn } from 'node:child_process'
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createServer } from 'vite'
import { bringCompanyIn, takeCompanyOut } from './company-overlay.mjs'
import { BRAND_FILE, brandProblem, checkDoor, checkEdition, defaultEditionTheme, devSettings, doorFile, editionThemeId, feedUrl, tryConfig, tryEnv, tryFeatures } from './edition-tools.mjs'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const args = process.argv.slice(2)
const flag = (name) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : undefined
}
const file = args.find((a, i) => !a.startsWith('--') && !['--themes', '--theme', '--brand', '--company', '--features', '--pack'].includes(args[i - 1]))
// --pack <folder>, as many as wanted: the debug build installs each at start (packs.rs CASTLE_TRY_PACKS)
const packs = args.flatMap((a, i) => (a === '--pack' && args[i + 1] ? [resolve(args[i + 1])] : []))
if (!file) {
  console.error('Usage: node scripts/edition-try.mjs <edition.json> [--themes <folder> [--theme <name>]] [--brand <wordmark.png>] [--features a,b,c] [--dev]')
  process.exit(2)
}

const edition = checkEdition(JSON.parse(readFileSync(resolve(file), 'utf8')))
const features = tryFeatures(flag('--features'))
// an edition with its own database: the door beside the definition, when there is one
const door = existsSync(resolve(doorFile(file))) ? checkDoor(JSON.parse(readFileSync(resolve(doorFile(file)), 'utf8'))) : null

// the edition's wordmark, checked before anything is copied
const brand = args.includes('--brand') ? flag('--brand') : undefined
if (args.includes('--brand')) {
  const problem = brandProblem(brand, !!brand && existsSync(resolve(brand)))
  if (problem) {
    console.error(problem)
    process.exit(2)
  }
}

// the edition's themes, copied in for this run only
const themesFrom = flag('--themes')
const folders = themesFrom ? readdirSync(resolve(themesFrom), { withFileTypes: true }).filter((d) => d.isDirectory() && existsSync(join(resolve(themesFrom), d.name, 'theme.json')) && editionThemeId(d.name)).map((d) => d.name) : []
const theme = folders.length ? defaultEditionTheme(folders, flag('--theme') ?? '') : ''
const themesRoot = join(root, 'src', 'themes')
// every edition- folder in the themes, whoever left it (a try that was stopped hard, a build)
const takeThemesOut = () => {
  for (const d of readdirSync(themesRoot, { withFileTypes: true })) {
    if (d.isDirectory() && d.name.startsWith('edition-')) rmSync(join(themesRoot, d.name), { recursive: true, force: true })
  }
}
takeThemesOut()
process.on('exit', takeThemesOut)
for (const folder of folders) {
  const id = editionThemeId(folder)
  const to = join(themesRoot, id)
  cpSync(join(resolve(themesFrom), folder), to, { recursive: true })
  const manifest = JSON.parse(readFileSync(join(to, 'theme.json'), 'utf8'))
  writeFileSync(join(to, 'theme.json'), JSON.stringify({ ...manifest, id }, null, 2) + '\n')
}

// the wordmark, copied in for this run only; any an earlier run left is taken out first
const brandRoot = join(root, 'src', 'brand')
const takeBrandOut = () => {
  if (!existsSync(brandRoot)) return
  for (const f of readdirSync(brandRoot)) if (f.startsWith('edition-')) rmSync(join(brandRoot, f), { recursive: true, force: true })
}
takeBrandOut()
process.on('exit', takeBrandOut)
if (brand) {
  mkdirSync(brandRoot, { recursive: true })
  copyFileSync(resolve(brand), join(root, BRAND_FILE))
}

// a special edition's company features (private): copied in for this run only, built with --features company
const company = args.includes('--company') ? bringCompanyIn(root, flag('--company')) : (takeCompanyOut(root), null)
process.on('exit', () => takeCompanyOut(root))

// --dev: the edition's own settings borrow the developer's memory folder, companion app and names
if (args.includes('--dev')) {
  const appData = process.env.APPDATA ?? ''
  const readJson = (f) => (existsSync(f) ? JSON.parse(readFileSync(f, 'utf8')) : {})
  const own = readJson(join(appData, 'com.memorycore.castle', 'settings.json'))
  const mine = join(appData, edition.identifier, 'settings.json')
  if (!own.memoryFolder) console.warn('--dev: your own Castle has no memory folder yet, so the edition opens on its setup.')
  mkdirSync(dirname(mine), { recursive: true })
  writeFileSync(mine, JSON.stringify(devSettings(own, readJson(mine)), null, 2) + '\n')
  console.log(`--dev: ${edition.productName} uses ${own.memoryFolder ?? 'its own setup'}`)
}

// the values both halves read: Vite takes the VITE_ one, the Rust build the CASTLE_ ones
Object.assign(process.env, tryEnv(edition, feedUrl(edition.slug), theme, features, packs, door))
console.log(`Trying ${edition.productName} (${edition.slug}) with ${features.join(', ')}${theme ? `; themes ${folders.map(editionThemeId).join(', ')}, default ${theme}` : ''}${brand ? `; wordmark ${resolve(brand)}` : ''}${company ? `; company features from ${company}` : ''}`)

const server = await createServer({ root })
await server.listen()
server.printUrls()
const base = JSON.parse(readFileSync(join(root, 'src-tauri', 'tauri.conf.json'), 'utf8'))
const configFile = join(tmpdir(), `castle-try-${edition.slug}-${process.pid}.json`)
writeFileSync(configFile, JSON.stringify(tryConfig(edition, base, server.resolvedUrls.local[0])))
// tauri as a child: when it ends (the window closed, Ctrl+C, a failed build) this script is still here
const child = spawn('npx', ['tauri', 'dev', ...(company ? ['--features', 'company'] : []), '--config', process.platform === 'win32' ? `"${configFile}"` : configFile], { cwd: root, stdio: 'inherit', shell: process.platform === 'win32', env: process.env })
const finish = async (code) => {
  await server.close().catch(() => {})
  takeThemesOut()
  takeBrandOut()
  takeCompanyOut(root)
  rmSync(configFile, { force: true })
  process.exit(code ?? 0)
}
child.on('exit', (code) => finish(code))
child.on('error', () => finish(1))
for (const sig of ['SIGINT', 'SIGTERM']) process.on(sig, () => child.kill(sig))
