// node scripts/pack-try.mjs <pack folder or .castlepack> [--picture <file.webp>]
//
// Tries a pack in a test Castle before it is sealed: installs it, opens its room, listens for its errors, takes a
// picture, removes it. The last line it prints is the answer:
//   {"installed":true,"opened":true,"removed":true,"errors":[],"picture":"C:\\…\\pack.webp"}
//
//   installed  Castle took the pack: its files are the ones its pack.json names, and it may be opened
//   opened     its room showed its page, with something on it
//   removed    it is gone again: its folder, and its room in APPS. Castle never removes a room that may hold the
//              member's records (the permissions `finance`, `calendar`, `library`), and says so in errors
//   errors     what went wrong, in words: Castle's own sentence for a pack it refuses, and every error of the page
//   picture    the picture's full path, or null when none was asked for or the room never opened
//
// It ends with 0 when all three are true and there is no error, else with 1. The test Castle is the manual's
// practice Castle (scripts/manual/stage.mjs) with a home of its own that begins anew each time. It is built first
// when Castle changed since (some minutes). The member's own Castle is never touched. One at a time; Windows only.
import { existsSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { build, old, open, ownCastle, picture, ready } from './manual/stage.mjs'
import { PRACTICE_ID, touched } from './manual/tools.mjs'

const HOME = () => join(process.env.LOCALAPPDATA ?? '', 'CastlePackTry')
const wait = (ms) => new Promise((done) => setTimeout(done, ms))
/** How long a pack's page may take to show, and how long it is listened to after. */
const SHOWS = 15000
const LISTENS = 2500

/** What a page said by itself, as one line of `errors`; '' for what is no error. */
export function errorIn({ method, params }) {
  if (method === 'Runtime.exceptionThrown') {
    const { exception, text, url, lineNumber } = params.exceptionDetails
    const file = url ? url.replace(/^.*\/\/[^/]+\/[^/]+\//, '') : ''
    return `${(exception?.description ?? String(exception?.value ?? text)).split('\n')[0]}${file ? ` (${file}:${lineNumber + 1})` : ''}`
  }
  if (method === 'Runtime.consoleAPICalled' && ['error', 'assert'].includes(params.type)) return params.args.map((a) => String(a.value ?? a.description ?? a.type).split('\n')[0]).join(' ')
  if (method === 'Log.entryAdded' && params.entry.level === 'error') return `${params.entry.text}${params.entry.url ? ` (${params.entry.url})` : ''}`
  return ''
}

/** The answer's own verdict: whether the pack may go on to its seal. */
export const good = ({ installed, opened, removed, errors }) => installed && opened && removed && errors.length === 0

/** A pack folder, or a `.castlepack`; a pack's project folder gives its `dist`. */
export function sourceOf(path) {
  const at = resolve(path)
  const folder = [at, join(at, 'dist')].find((f) => existsSync(join(f, 'pack.json')))
  if (folder) return folder
  if (/\.castlepack$/i.test(at) && existsSync(at)) return at
  throw new Error(`No pack is at ${at}: a folder with a pack.json, or a .castlepack file.`)
}

/** Listens to every frame of a pack from its first line on: `sessions` are its frames, `errors` what they said. */
async function listen(page) {
  const sessions = []
  const errors = []
  page.on(({ method, params, sessionId }) => {
    if (method === 'Target.attachedToTarget') {
      const { sessionId: frame, targetInfo } = params
      if (targetInfo.type === 'iframe') sessions.push(frame)
      const ask = (name) => page.send(name, {}, frame).catch(() => {})
      ask('Runtime.enable')
      ask('Log.enable')
      ask('Runtime.runIfWaitingForDebugger')
    } else if (method === 'Target.detachedFromTarget') {
      const i = sessions.indexOf(params.sessionId)
      if (i >= 0) sessions.splice(i, 1)
    } else if (sessionId) {
      const said = errorIn({ method, params })
      if (said && !errors.includes(said)) errors.push(said)
    }
  })
  // held at its door until it is listened to, so its very first error is heard
  await page.send('Target.setAutoAttach', { autoAttach: true, waitForDebuggerOnStart: true, flatten: true })
  return { sessions, errors }
}

// something a member can see: words, or anything drawn that has a size
const SHOWN = `document.readyState === 'complete' && !!document.body && (document.body.innerText.trim() !== '' || [...document.body.querySelectorAll('img, svg, canvas, video, button, input')].some((x) => x.getBoundingClientRect().width > 4))`

export async function tryPack(path, pictureFile) {
  const source = sourceOf(path)
  const answer = { installed: false, opened: false, removed: false, errors: [], picture: null }
  const castle = await open({ root: HOME(), fresh: true })
  const { page, at } = castle
  try {
    await ready(page)
    const heard = await listen(page)
    const invoke = (name, args) => page.evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(name)}, ${JSON.stringify(args)})`)
    const room = (id) => `[data-room=${JSON.stringify(`pack-${id}`)}]`
    const until = async (test, limit) => {
      for (const end = Date.now() + limit; Date.now() < end; await wait(200)) if (await test()) return true
      return false
    }
    const there = (what) => page.evaluate(`!!document.querySelector(${JSON.stringify(what)})`)
    const news = () => page.evaluate("window.dispatchEvent(new Event('castle-packs-changed'))")

    // a refusal is Castle's own sentence, and it leaves nothing behind to open or remove
    const pack = await invoke('pack_install', { path: source }).catch((reason) => void answer.errors.push(String(reason.message)))
    if (!pack) return answer
    answer.installed = pack.ok
    if (pack.problem) answer.errors.push(pack.problem)

    await news()
    await page.evaluate(`document.querySelector(".tab[data-tab='launcher']").click()`)
    if (await until(() => there(`${room(pack.id)} .open`), 5000)) {
      await page.evaluate(`document.querySelector(${JSON.stringify(`${room(pack.id)} .open`)}).click()`)
      const shows = () => heard.sessions.length > 0 && page.evaluate(SHOWN, heard.sessions.at(-1)).catch(() => false)
      answer.opened = await until(shows, SHOWS)
      await wait(answer.opened ? LISTENS : 0)
      const problem = await page.evaluate("document.querySelector('.pack-problem p')?.innerText ?? ''")
      if (problem && !answer.errors.includes(problem)) answer.errors.push(problem)
      else if (!answer.opened) answer.errors.push(`Its page showed nothing in ${SHOWS / 1000} seconds.`)
      if (pictureFile) {
        answer.picture = resolve(pictureFile)
        await picture(page, answer.picture)
      }
    } else answer.errors.push('Its room did not come into APPS.')
    answer.errors.push(...heard.errors)

    const folder = join(at.roaming, PRACTICE_ID, 'packs', pack.id)
    const was = existsSync(folder)
    const refused = await invoke('pack_remove', { id: pack.id, removeData: true }).then(() => '', (reason) => String(reason.message))
    await news()
    await page.evaluate(`document.querySelector(".tab[data-tab='launcher']").click()`)
    answer.removed = was && !existsSync(folder) && (await until(async () => !(await there(room(pack.id))), 5000))
    if (!answer.removed) answer.errors.push(refused || 'It was not removed whole.')
    return answer
  } finally {
    await castle.stop()
  }
}

async function main(args) {
  const i = args.indexOf('--picture')
  const pictureFile = i >= 0 ? args[i + 1] : undefined
  const path = args.find((a, n) => !a.startsWith('--') && (i < 0 || n !== i + 1))
  if (!path || (i >= 0 && !pictureFile)) throw new Error('Usage: node scripts/pack-try.mjs <pack folder or .castlepack> [--picture <file.webp>]')
  sourceOf(path) // said before anything is built
  if (old()) build()
  const before = ownCastle()
  const answer = await tryPack(path, pictureFile)
  const mine = touched(before, ownCastle())
  if (mine.length) console.error(`Your own Castle changed meanwhile: ${mine.join(', ')}. (It does so by itself while it is open.)`)
  return answer
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main(process.argv.slice(2)).then(
    (answer) => {
      console.log(JSON.stringify(answer))
      process.exit(good(answer) ? 0 : 1)
    },
    (reason) => {
      console.log(JSON.stringify({ installed: false, opened: false, removed: false, errors: [reason.message], picture: null }))
      process.exit(1)
    },
  )
}
