// node scripts/edition-build.mjs <edition.json> [--icon <square.png>] [--themes <folder> [--theme <name>]] [--brand <wordmark.png>] [--company <folder>] [--base <https folder>] [--dry]
//
// Builds one client edition of Castle (docs/editions.md). The edition file has the shape the
// Portfolio's private door returns ({ slug, productName, identifier, urlScheme, colors }); it is
// never kept in this repo (editions.local/ is ignored). The private build repo fetches it with the
// Release key and calls this script; a local test edition is a file in editions.local/.
//
//  1. checks the edition                      (edition-tools.mjs)
//  2. makes its icons from --icon             (src-tauri/icons-edition/, ignored)
//  3. writes the overlay                      (src-tauri/tauri.edition.conf.json, ignored)
//  3b. copies its own themes in, from --themes (src/themes/edition-<folder>/, ignored, removed after)
//  3c. copies its wordmark in, from --brand    (src/brand/edition-wordmark.png, ignored, removed after)
//  4. builds the official way with its values (CASTLE_OFFICIAL + CASTLE_EDITION_*)
//  5. puts the installer, its .sig and latest.json in release-out/editions/<slug>/
//
// --base is the https folder the installers are downloaded from (the edition's folder in the
// Portfolio's storage); without it latest.json is not written. --dry stops after step 3.
// --themes is the edition's folder of themes (one sub-folder per theme, each with its theme.json), kept in
// the private build repo; --theme names the default one (else the first by name). THEME then lists only them.
// --brand is the edition's wordmark, a .png the top bar shows in place of "MEMORYCORE <word>".
// The signing key comes from TAURI_SIGNING_PRIVATE_KEY (and _PASSWORD), as for the public release.
import { spawnSync } from 'node:child_process'
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { assetName, changelogSection, latestJson, versionOf } from './release-tools.mjs'
import { bringCompanyIn, takeCompanyOut, withCompany } from './company-overlay.mjs'
import { BRAND_FILE, brandProblem, checkDoor, checkEdition, defaultEditionTheme, doorFile, editionDownloadUrl, editionEnv, editionOverlay, editionThemeId, feedUrl } from './edition-tools.mjs'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const tauri = join(root, 'src-tauri')
const args = process.argv.slice(2)
const flag = (name) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : undefined
}
const file = args.find((a, i) => !a.startsWith('--') && !['--icon', '--base', '--themes', '--theme', '--brand', '--company'].includes(args[i - 1]))
if (!file) {
  console.error('Usage: node scripts/edition-build.mjs <edition.json> [--icon <square.png>] [--themes <folder> [--theme <name>]] [--brand <wordmark.png>] [--base <https folder>] [--dry]')
  process.exit(2)
}

const run = (command, list, env) => {
  const r = spawnSync(command, list, { cwd: root, stdio: 'inherit', shell: process.platform === 'win32', env: { ...process.env, ...env } })
  if (r.status !== 0) process.exit(r.status ?? 1)
}

// 1. the edition
const edition = checkEdition(JSON.parse(readFileSync(resolve(file), 'utf8')))
const feed = feedUrl(edition.slug)
console.log(`Edition ${edition.productName} (${edition.slug}) - feed ${feed}`)
// an edition with its own database: the door beside the definition (the Keep never writes it)
const door = existsSync(resolve(doorFile(file))) ? checkDoor(JSON.parse(readFileSync(resolve(doorFile(file)), 'utf8'))) : null
if (door?.host) console.log(`Database door: ${door.host}:${door.port}/${door.name}${door.tls === false ? " (no TLS: this PC only)" : ""}`)
if (door?.rooms) console.log(`Rooms it ships: ${door.rooms.join(", ")}`)

// 2. its icons
let icons = []
const icon = flag('--icon')
if (icon) {
  const out = join(tauri, 'icons-edition')
  rmSync(out, { recursive: true, force: true })
  run('npx', ['tauri', 'icon', `"${resolve(icon)}"`, '--output', `"${out}"`])
  icons = ['32x32.png', '128x128.png', '128x128@2x.png', 'icon.ico', 'icon.icns'].filter((f) => existsSync(join(out, f))).map((f) => `icons-edition/${f}`)
} else {
  console.warn('No --icon: the edition keeps Castle\'s own icon.')
}

// 3. the overlay
const base = JSON.parse(readFileSync(join(tauri, 'tauri.conf.json'), 'utf8'))
const official = JSON.parse(readFileSync(join(tauri, 'tauri.official.conf.json'), 'utf8'))
const overlay = editionOverlay(edition, { base, official, feed, icons })
const overlayFile = join(tauri, 'tauri.edition.conf.json')
writeFileSync(overlayFile, JSON.stringify(overlay, null, 2) + '\n')
// 3b. its own themes: their folders now, copied in only for a real build (below)
const themesFrom = flag('--themes')
const themeFolders = themesFrom ? readdirSync(resolve(themesFrom), { withFileTypes: true }).filter((d) => d.isDirectory() && existsSync(join(resolve(themesFrom), d.name, 'theme.json'))).map((d) => d.name) : []
if (themesFrom && !themeFolders.length) {
  console.error(`No theme folder with a theme.json in ${themesFrom}.`)
  process.exit(2)
}
const badTheme = themeFolders.find((f) => !editionThemeId(f))
if (badTheme) {
  console.error(`The theme folder "${badTheme}" needs a plain name: 2 to 40 of a-z, 0-9 and -.`)
  process.exit(2)
}
// 3c. its wordmark: checked now, copied in only for a real build (below)
const brand = args.includes('--brand') ? flag('--brand') : undefined
if (args.includes('--brand')) {
  const problem = brandProblem(brand, !!brand && existsSync(resolve(brand)))
  if (problem) {
    console.error(problem)
    process.exit(2)
  }
}
const defaultTheme = themeFolders.length ? defaultEditionTheme(themeFolders, flag('--theme') ?? '') : ''
const env = { ...editionEnv(edition, feed, defaultTheme, door), CASTLE_OFFICIAL: '1' }
if (themeFolders.length) console.log(`Themes: ${themeFolders.map(editionThemeId).join(', ')} (default ${defaultTheme})`)
if (brand) console.log(`Wordmark: ${resolve(brand)} (copied to ${BRAND_FILE} for the build)`)
console.log(`Overlay written: ${overlayFile}`)
if (args.includes('--dry')) {
  for (const [k, v] of Object.entries(env)) console.log(`${k}=${v}`)
  process.exit(0)
}
if (!process.env.TAURI_SIGNING_PRIVATE_KEY) console.warn('TAURI_SIGNING_PRIVATE_KEY is not set: the installer will not be signed, so it cannot update itself.')

// 3b. the themes go in for this build only, and leave again whatever happens next
const themesRoot = join(root, 'src', 'themes')
const copied = []
const takeThemesOut = () => {
  for (const dir of copied.splice(0)) rmSync(dir, { recursive: true, force: true })
}
process.on('exit', takeThemesOut)
for (const folder of themeFolders) {
  const id = editionThemeId(folder)
  const to = join(themesRoot, id)
  rmSync(to, { recursive: true, force: true })
  cpSync(join(resolve(themesFrom), folder), to, { recursive: true })
  copied.push(to)
  const manifest = JSON.parse(readFileSync(join(to, 'theme.json'), 'utf8'))
  writeFileSync(join(to, 'theme.json'), JSON.stringify({ ...manifest, id }, null, 2) + '\n')
}

// 3c. the wordmark goes in for this build only too, and any an earlier run left is taken out first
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

// 3d. a special edition's company features (private), copied in for this build only
const company = args.includes('--company') ? bringCompanyIn(root, flag('--company')) : (takeCompanyOut(root), null)
process.on('exit', () => takeCompanyOut(root))
if (company) console.log(`Company features: ${company} (built with --features company)`)

// 4. the build
run('npx', ['tauri', 'build', '--features', company ? withCompany('official') : 'official', '--config', '"src-tauri/tauri.edition.conf.json"'], env)

// 5. the files
const version = versionOf(readFileSync(join(root, 'package.json'), 'utf8'))
const nsis = join(tauri, 'target', 'release', 'bundle', 'nsis')
const made = existsSync(nsis) ? readdirSync(nsis) : []
const installer = made.find((f) => f.startsWith(edition.productName) && f.includes(`_${version}_`) && f.endsWith('-setup.exe'))
if (!installer) {
  console.error(`No ${edition.productName} ${version} installer in ${nsis}.`)
  process.exit(1)
}
const out = join(root, 'release-out', 'editions', edition.slug)
mkdirSync(out, { recursive: true })
const asset = assetName(installer)
copyFileSync(join(nsis, installer), join(out, asset))
const signed = made.includes(`${installer}.sig`)
if (signed) copyFileSync(join(nsis, `${installer}.sig`), join(out, `${asset}.sig`))
const download = flag('--base')
if (signed && download) {
  const notes = changelogSection(readFileSync(join(root, 'CHANGELOG.md'), 'utf8'), version)
  const latest = latestJson({ version, notes, date: Date.now(), signature: readFileSync(join(nsis, `${installer}.sig`), 'utf8'), url: editionDownloadUrl(download, asset) })
  writeFileSync(join(out, 'latest.json'), JSON.stringify(latest, null, 2) + '\n')
}
console.log(`${edition.productName} ${version} in ${out}: ${asset}${signed ? `, ${asset}.sig` : ' (unsigned)'}${signed && download ? ', latest.json' : ''}`)
