// What a pack may ask Castle for, and nothing else (Knowledge as Currency, the loader). A pack runs in
// a sealed frame with no way to reach Castle except by asking through the bridge (PackRoom.vue); each
// ask names an operation, and this catalogue says which permission opens it and which of Castle's
// doors answers it. An operation not here does not exist for a pack. The Rust side keeps the same
// list of permissions (packs.rs, KNOWN_PERMISSIONS) and refuses to install a pack that asks for more.
//
// A pack's words are data: nothing it sends is ever handed to the companion as an instruction, and
// no operation here can start the companion, a terminal or any CLI.

/** What no pack may ever do - said plainly in Settings beside each pack. */
export const NEVER = [
  'reach the internet',
  'run a terminal, a program or your companion',
  'read your keys or passwords',
  'change Settings',
  "read other rooms' data",
  'open files outside its own pack, except files you drop on it',
]

/** What each permission means, in words a member reads. */
export const PERMISSION_WORDS = {
  finance: 'read and keep the receipts in FINANCE',
  'media.open': 'show and open the pictures FINANCE gives it',
  'files.drop': 'receive files you drop on its room',
}

/**
 * op -> { permission, command (a Castle door) or local (answered by the room itself), args (the
 * door's arguments, built only from what the pack may say), check (the ask is refused when false) }.
 */
export const CATALOGUE = {
  'finance.month': { permission: 'finance', command: 'finance_month', args: (a) => ({ month: typeof a?.month === 'string' ? a.month : null }) },
  'finance.decide': {
    permission: 'finance',
    command: 'finance_decide',
    args: (a) => ({ id: a?.id, keep: a?.keep === true, edits: a?.edits && typeof a.edits === 'object' ? a.edits : null }),
    check: (a) => a?.id !== undefined && a?.id !== null,
  },
  'finance.export': { permission: 'finance', command: 'finance_export', args: (a) => ({ month: typeof a?.month === 'string' ? a.month : null }) },
  // only files the member dropped on this room, in this visit
  'finance.drop': {
    permission: 'finance',
    command: 'finance_drop',
    args: (a) => ({ paths: a.paths }),
    check: (a, ctx) => Array.isArray(a?.paths) && a.paths.length > 0 && a.paths.every((p) => ctx.dropped.has(p)),
  },
  // only pictures Castle itself handed this pack in an answer
  'media.open': { permission: 'media.open', command: 'media_open', args: (a) => ({ path: a.path, folder: false }), check: (a, ctx) => ctx.pictures.has(a?.path) },
  'media.url': { permission: 'media.open', local: 'url', args: (a) => ({ path: a.path }), check: (a, ctx) => ctx.pictures.has(a?.path) },
}

/**
 * Resolves one ask from a pack holding `permissions`. `ctx` = { pictures: Set, dropped: Set } (what
 * Castle handed this pack in this visit). Answers { command | local, args } or { error } in plain words.
 */
export function resolveAsk(permissions = [], op, args, ctx = { pictures: new Set(), dropped: new Set() }) {
  const entry = Object.prototype.hasOwnProperty.call(CATALOGUE, op) ? CATALOGUE[op] : null
  if (!entry) return { error: `A pack cannot ask for "${String(op).slice(0, 60)}".` }
  if (!permissions.includes(entry.permission)) return { error: `This pack did not ask for "${entry.permission}" when it was installed.` }
  if (entry.check && !entry.check(args, ctx)) return { error: 'That ask is not allowed.' }
  return entry.local ? { local: entry.local, args: entry.args(args) } : { command: entry.command, args: entry.args(args) }
}

/** Every picture path inside an answer (rows' `pictureFile`), so the pack may show or open those. */
export function picturesIn(value, out = new Set()) {
  if (Array.isArray(value)) value.forEach((v) => picturesIn(v, out))
  else if (value && typeof value === 'object') {
    for (const [k, v] of Object.entries(value)) {
      if (k === 'pictureFile' && typeof v === 'string' && v) out.add(v)
      else picturesIn(v, out)
    }
  }
  return out
}

/** Is `data` a well-formed ask from a pack? { castlePack: 1, id, op, args } */
export function isAsk(data) {
  return !!data && data.castlePack === 1 && (typeof data.id === 'number' || typeof data.id === 'string') && typeof data.op === 'string'
}

/** The sealed address of a pack's first page, on this platform. */
export function packAddress(id, windows = /windows/i.test(globalThis.navigator?.userAgent ?? '')) {
  const safe = encodeURIComponent(String(id))
  return windows ? `http://castlepack.localhost/${safe}/` : `castlepack://localhost/${safe}/`
}

/**
 * The report a member may send a pack's maker when Castle cannot put it right without changing the
 * pack (nothing is sent by itself; the member copies it). Plain facts only - never their files or data.
 */
export function makerReport({ id, name, problem, castle, when = new Date() }) {
  return [
    `Pack: ${name || id} (${id})`,
    `What happened: ${problem}`,
    castle ? `Castle: ${castle}` : null,
    `When: ${when.toISOString().slice(0, 16).replace('T', ' ')} UTC`,
  ]
    .filter(Boolean)
    .join('\n')
}

