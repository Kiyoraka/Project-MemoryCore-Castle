// node scripts/edition-try.mjs <edition.json> [--themes <folder> [--theme <name>]] [--features a,b,c]
//
// Tries a client edition in a developer build before it is built for real (his word, Dec 5 2026: "I
// need to test the izwan so when i gate to him, it has no problem"). It runs the dev Castle as that
// edition: its own name, settings folder, data folder and keyring (edition.rs), so it sits beside the
// member's own Castle and never touches its memory or settings; its rooms come from --features
// (entitlement.rs CASTLE_EDITION_PREVIEW, honoured only by a developer build), so no Portfolio account
// is needed. The edition's themes are copied in while it runs and taken out when it ends - tauri runs as
// a child process, so this script outlives it and always cleans up, and any edition- folder an earlier
// run left behind is taken out first. Its Rust is built in its own folder (src-tauri/target-try), so the
// public dev build is not rebuilt each time.
import { spawn } from 'node:child_process'
import { cpSync, existsSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createServer } from 'vite'
import { checkEdition, defaultEditionTheme, editionThemeId, feedUrl, tryConfig, tryEnv, tryFeatures } from './edition-tools.mjs'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const args = process.argv.slice(2)
const flag = (name) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : undefined
}
const file = args.find((a, i) => !a.startsWith('--') && !['--themes', '--theme', '--features'].includes(args[i - 1]))
if (!file) {
  console.error('Usage: node scripts/edition-try.mjs <edition.json> [--themes <folder> [--theme <name>]] [--features a,b,c]')
  process.exit(2)
}

const edition = checkEdition(JSON.parse(readFileSync(resolve(file), 'utf8')))
const features = tryFeatures(flag('--features'))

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

// the values both halves read: Vite takes the VITE_ one, the Rust build the CASTLE_ ones
Object.assign(process.env, tryEnv(edition, feedUrl(edition.slug), theme, features))
console.log(`Trying ${edition.productName} (${edition.slug}) with ${features.join(', ')}${theme ? `; themes ${folders.map(editionThemeId).join(', ')}, default ${theme}` : ''}`)

const server = await createServer({ root })
await server.listen()
server.printUrls()
const base = JSON.parse(readFileSync(join(root, 'src-tauri', 'tauri.conf.json'), 'utf8'))
const configFile = join(tmpdir(), `castle-try-${edition.slug}.json`)
writeFileSync(configFile, JSON.stringify(tryConfig(edition, base, server.resolvedUrls.local[0])))
// tauri as a child: when it ends (the window closed, Ctrl+C, a failed build) this script is still here
const child = spawn('npx', ['tauri', 'dev', '--config', process.platform === 'win32' ? `"${configFile}"` : configFile], { cwd: root, stdio: 'inherit', shell: process.platform === 'win32', env: process.env })
const finish = async (code) => {
  await server.close().catch(() => {})
  takeThemesOut()
  rmSync(configFile, { force: true })
  process.exit(code ?? 0)
}
child.on('exit', (code) => finish(code))
child.on('error', () => finish(1))
for (const sig of ['SIGINT', 'SIGTERM']) process.on(sig, () => child.kill(sig))
