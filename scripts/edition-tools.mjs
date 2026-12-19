// A client edition's pure parts (docs/editions.md), shared by edition-build.mjs and its tests: the
// edition as the Portfolio's private door gives it, checked; the Tauri overlay it builds with; the
// CASTLE_EDITION_* values edition.rs reads; and its update feed. No client is named in this repo.

export const PORTFOLIO = 'https://www.afifmaahi-portfolio.com'
export const PUBLIC_ID = 'com.memorycore.castle'
export const PUBLIC_SCHEME = 'memorycore-castle'

const SLUG = /^[a-z0-9-]{2,32}$/
const COLOUR = /^#[0-9a-f]{6}$/i

// The edition as the Portfolio's door returns it ({ slug, productName, identifier, urlScheme,
// colors: { primary, accent } }), checked: its values, or throws with every problem named.
export function checkEdition(e) {
  const problems = []
  if (!SLUG.test(e?.slug ?? '')) problems.push('slug: 2 to 32 of a-z, 0-9 and -')
  if (!String(e?.productName ?? '').trim()) problems.push('productName is missing')
  if (!/^[a-z][a-z0-9]*(\.[a-z0-9-]+){2,}$/.test(e?.identifier ?? '')) problems.push('identifier: like com.memorycore.castle.<slug>')
  if (e?.identifier === PUBLIC_ID) problems.push('identifier: an edition never takes the public Castle\'s')
  if (!/^[a-z][a-z0-9+.-]*$/.test(e?.urlScheme ?? '')) problems.push('urlScheme: like memorycore-castle-<slug>')
  if (e?.urlScheme === PUBLIC_SCHEME) problems.push('urlScheme: an edition never takes the public Castle\'s')
  for (const key of ['primary', 'accent']) {
    const c = e?.colors?.[key]
    if (c != null && !COLOUR.test(c)) problems.push(`colors.${key}: #rrggbb`)
  }
  if (problems.length) throw new Error(`The edition cannot be built:\n- ${problems.join('\n- ')}`)
  return {
    slug: e.slug,
    productName: e.productName.trim(),
    identifier: e.identifier,
    urlScheme: e.urlScheme,
    colors: { primary: e.colors?.primary ?? null, accent: e.colors?.accent ?? null },
  }
}

// An edition with its own database (docs/editions.md, "An edition with its own database"): where its
// people sign in. It lives beside the definition as <slug>.door.json, because the Keep writes the
// definition afresh from the Portfolio at every Publish. Only the address: no user or password, ever.
const HOST = /^(?=.{1,253}$)[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?(\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)*$/i
const DB_NAME = /^[A-Za-z0-9_]{1,64}$/
const CERT = /^(-----BEGIN CERTIFICATE-----[A-Za-z0-9+/=\s]+-----END CERTIFICATE-----\s*)+$/

/** The door file that sits beside an edition's definition (`x/demo.json` -> `x/demo.door.json`). Pure. */
export function doorFile(definition) {
  return String(definition).replace(/\.json$/i, '') + '.door.json'
}

// Castle's own rooms an edition may ship (settings.rs ROOMS, kept in step by a test), with HOME and COMPANY.
export const KNOWN_ROOMS = ['home', 'company', 'widgets', 'theme', 'apps', 'myprofile', 'diary', 'projects', 'library', 'appearance', 'studio', 'story', 'world', 'chat', 'dev', 'market', 'messaging', 'automations', 'calendar', 'finance', 'worldsmith', 'scriptorium', 'photo', 'music', 'command']

/** The edition's own door file ({ host, port, name, ca?, tls?, rooms? }), checked: its values, or throws
 *  with every problem named.
 *  - host, port and name (all three, or none): where its people sign in, an edition with its own database.
 *    `ca` is the database's own public certificate (DigitalOcean signs with its own CA), PEM text; `tls`
 *    false only for a database on this PC (a demo). No user or password, ever: any other key is refused.
 *  - rooms: the rooms this edition ships (nobody can open another), from KNOWN_ROOMS. */
export function checkDoor(d) {
  const problems = []
  const hasDb = ['host', 'port', 'name'].some((k) => d?.[k] != null && d[k] !== '')
  if (hasDb) {
    if (!HOST.test(d?.host ?? '')) problems.push('host: a host name like db-mysql-sgp1-12345-do-user-1-0.k.db.ondigitalocean.com')
    const port = Number(d?.port)
    if (!Number.isInteger(port) || port < 1 || port > 65535) problems.push('port: 1 to 65535')
    if (!DB_NAME.test(d?.name ?? '')) problems.push('name: the database, 1 to 64 of A-Z, a-z, 0-9 and _')
    if (d?.ca != null && !CERT.test(String(d.ca).trim())) problems.push('ca: the PEM text of one or more certificates (-----BEGIN CERTIFICATE----- ...)')
    if (d?.tls != null && typeof d.tls !== 'boolean') problems.push('tls: true or false')
    if (d?.tls === false && !['localhost', '127.0.0.1'].includes(String(d?.host).toLowerCase())) problems.push('tls: only a database on this PC (localhost) may go without it')
  } else if (d?.ca != null || d?.tls != null) {
    problems.push('ca and tls belong with a host, port and name')
  }
  let rooms = null
  if (d?.rooms != null) {
    if (!Array.isArray(d.rooms) || !d.rooms.length) problems.push('rooms: a list of room ids')
    else {
      const unknown = d.rooms.filter((r) => !KNOWN_ROOMS.includes(r))
      if (unknown.length) problems.push(`rooms: not Castle's rooms (${unknown.join(', ')})`)
      rooms = [...new Set(['home', ...d.rooms])]
    }
  }
  if (!hasDb && d?.rooms == null) problems.push('the door names nothing: a host, port and name, or rooms')
  const extra = Object.keys(d ?? {}).filter((k) => !['host', 'port', 'name', 'ca', 'tls', 'rooms'].includes(k))
  if (extra.length) problems.push(`only host, port, name, ca, tls and rooms belong here (not ${extra.join(', ')})`)
  if (problems.length) throw new Error(`The edition's door cannot be used:\n- ${problems.join('\n- ')}`)
  return {
    host: hasDb ? d.host.toLowerCase() : null,
    port: hasDb ? Number(d.port) : null,
    name: hasDb ? d.name : null,
    ca: hasDb && d.ca != null ? String(d.ca).trim() : null,
    tls: hasDb ? d.tls !== false : null,
    rooms,
  }
}

// The edition's own update feed, through the Portfolio (it redirects to the edition's latest.json).
export function feedUrl(slug, portfolio = PORTFOLIO) {
  return `${portfolio}/api/public/castle/editions/${slug}/latest.json`
}

// What edition.rs reads at build time; `theme` (an edition theme's id, edition-<folder>) is the page's
// default theme, read by src/themes/loader.js from the Vite value. `door` (checkDoor's answer) makes
// it an edition with its own database.
export function editionEnv(e, feed, theme = '', door = null) {
  const colours = [e.colors.primary, e.colors.accent].filter(Boolean).join(',')
  return {
    ...(theme ? { VITE_CASTLE_EDITION_THEME: theme } : {}),
    CASTLE_EDITION_SLUG: e.slug,
    CASTLE_EDITION_NAME: e.productName,
    CASTLE_EDITION_ID: e.identifier,
    CASTLE_EDITION_SCHEME: e.urlScheme,
    CASTLE_EDITION_FEED: feed,
    CASTLE_EDITION_COLOURS: colours,
    ...(door?.host ? { CASTLE_EDITION_DB_HOST: door.host, CASTLE_EDITION_DB_PORT: String(door.port), CASTLE_EDITION_DB_NAME: door.name } : {}),
    ...(door?.host && door.ca ? { CASTLE_EDITION_DB_CA: door.ca } : {}),
    ...(door?.host && door.tls === false ? { CASTLE_EDITION_DB_TLS: '0' } : {}),
    ...(door?.rooms ? { CASTLE_EDITION_ROOMS: door.rooms.join(',') } : {}),
  }
}

// The overlay merged onto tauri.conf.json. Tauri merges a list whole, so the main window is copied
// from the base with the edition's title. The official overlay's updater settings come along, with
// the edition's own feed. `icons` are the edition's icon files, relative to src-tauri. Its installer
// carries the takeover hook (src-tauri/windows/edition-takeover.nsh): it removes the public Castle
// and keeps its data, which the edition's first start brings across (takeover.rs).
export const TAKEOVER_HOOK = 'windows/edition-takeover.nsh'

export function editionOverlay(e, { base, official, feed, icons }) {
  const windows = (base?.app?.windows ?? []).map((w) => (w.label === 'main' ? { ...w, title: e.productName } : w))
  const updater = official?.plugins?.updater ?? {}
  return {
    productName: e.productName,
    // its own program file, so an installer that closes a running Castle by name never closes another edition's
    mainBinaryName: `memorycore-castle-${e.slug}`,
    identifier: e.identifier,
    app: { windows },
    bundle: { ...(official?.bundle ?? {}), ...(icons?.length ? { icon: icons } : {}), windows: { nsis: { installerHooks: TAKEOVER_HOOK } } },
    plugins: { updater: { ...updater, endpoints: [feed] } },
  }
}

// Where an installer is downloaded from: the edition's folder in the Portfolio's file storage.
export function editionDownloadUrl(base, asset) {
  if (!/^https:\/\//.test(base ?? '')) throw new Error('The download base must be an https address (the edition\'s folder).')
  return `${base.replace(/\/+$/, '')}/${encodeURIComponent(asset)}`
}

// An edition's themes (edition-build.mjs --themes <folder>): each sub-folder holding a theme.json is one
// theme, copied in as src/themes/edition-<folder> so THEME lists only them (loader.js keepForEdition).
const THEME_FOLDER = /^[a-z0-9-]{2,40}$/

/** The id an edition theme takes from its folder's name, or null for a name that is not plain. */
export function editionThemeId(folder) {
  return THEME_FOLDER.test(folder ?? '') ? `edition-${folder}` : null
}

/** The default among the edition's theme folders: the one named, else the first by name; null for none. */
export function defaultEditionTheme(folders, named = '') {
  const ids = folders.map(editionThemeId).filter(Boolean).sort()
  if (named) {
    const wanted = editionThemeId(named)
    if (!ids.includes(wanted)) throw new Error(`The theme ${named} is not among the edition's themes.`)
    return wanted
  }
  return ids[0] ?? null
}

// The edition's wordmark: one picture shown in the top bar in place of "MEMORYCORE <word>".
// It is copied here for one build or try only, and taken out again (ignored).
export const BRAND_FILE = 'src/brand/edition-wordmark.png'

/** Why the --brand file cannot be the wordmark, in one sentence; '' when it can. */
export function brandProblem(file, exists) {
  if (!file) return 'The --brand flag needs a picture: --brand <wordmark.png>.'
  if (!/\.png$/i.test(file)) return `The wordmark ${file} is not a .png picture.`
  if (!exists) return `There is no wordmark at ${file}.`
  return ''
}

// Trying an edition in a developer build (scripts/edition-try.mjs): its features stand in for the account's
// answer (entitlement.rs CASTLE_EDITION_PREVIEW), so it opens without the Portfolio.
export const TRY_FEATURES = ['theme', 'library', 'scriptorium', 'diary']

/** The features a try opens, plain and each once; the edition's basic rooms when none are named. */
export function tryFeatures(list) {
  const words = String(list ?? '').split(',').map((f) => f.trim().toLowerCase()).filter(Boolean)
  const plain = words.filter((f) => /^[a-z0-9-]{2,40}$/.test(f))
  return [...new Set(plain.length ? plain : TRY_FEATURES)]
}

/** The values a try runs with: the build's, the try's features, and its own Rust folder. An edition
 *  with its own database signs in for real (its people and their rooms are in that database), so its
 *  try carries no preview features. */
export function tryEnv(e, feed, theme, features, packs = [], door = null) {
  const preview = door?.host ? {} : { CASTLE_EDITION_PREVIEW: features.join(',') }
  return { ...editionEnv(e, feed, theme, door), ...preview, CARGO_TARGET_DIR: 'target-try', CASTLE_TRY_PACKS: packs.join(';') }
}

/** The config a try's `tauri dev` merges: the dev page's address and the edition's own names and window. */
export function tryConfig(e, base, devUrl) {
  const windows = (base?.app?.windows ?? []).map((w) => (w.label === 'main' ? { ...w, title: e.productName } : w))
  return { build: { devUrl }, productName: e.productName, identifier: e.identifier, app: { windows } }
}

// --dev (his word, Dec 5 2026: "let me enter right away as dev"): the tried edition borrows the developer's
// own Castle's memory folder, companion app and names, and skips its setup. Only what the edition's own
// settings lack is filled; nothing else of the developer's Castle comes along (keys stay in its keyring).
export const DEV_FIELDS = ['memoryFolder', 'cli', 'companionName', 'memberName']

/** The edition's settings with the developer's fields filled where it lacks them, and setup done. Pure. */
export function devSettings(own, edition) {
  const out = { ...(edition ?? {}) }
  for (const f of DEV_FIELDS) {
    const empty = out[f] == null || out[f] === ''
    if (empty && own?.[f] != null && own[f] !== '') out[f] = own[f]
  }
  if (out.memoryFolder) out.setupDone = true
  return out
}
