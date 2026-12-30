// npm run manual:shots [-- --only apps-1,home-2] [-- --changed]
// npm run manual:shots -- --features [--only home,settings-about]
//   --root <folder>   another practice home than the usual one (stage.mjs --root <folder> --database makes it)
//
// Takes the manual's pictures in the practice Castle (stage.mjs), as docs/manual/shots.json lists them: the steps a
// member would take, a ring and a number on what to press, the page read for private words, a WebP in docs/manual.
// docs/manual/shots.lock.json keeps the fingerprint of each picture's screen, so a changed screen is known.
// --features writes the names of everything that can be pressed, in each room and Settings page, to features.json.
import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { SETTINGS_SECTIONS } from '../../src/components/settings/settingsnav.js'
import { WIDGETS } from '../../src/components/widgets/widgetplaces.js'
import { door, open, ownCastle, ready } from './stage.mjs'
import { featureNames, oldShots, privateIn, screenPrint, SHOWN_HOME, shotProblems, touched } from './tools.mjs'

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..')
const folder = join(repo, 'docs', 'manual')
const json = (name, none) => (existsSync(join(folder, name)) ? JSON.parse(readFileSync(join(folder, name), 'utf8')) : none)
const keep = (name, what) => writeFileSync(join(folder, name), `${JSON.stringify(what, null, 2)}\n`)
const source = (file) => (existsSync(join(repo, file)) ? readFileSync(join(repo, file), 'utf8') : null)
const wait = (ms) => new Promise((done) => setTimeout(done, ms))

// One size for every picture, whatever screen it is taken on; the guide shows them at this shape.
const SIZE = { width: 1440, height: 900 }
const SHOWN = { x: 0, y: 0, width: 1440, height: 810 }
const HEAVIEST = 145 * 1024
const QUALITIES = [82, 76, 70, 62, 54, 46]
// what shows this computer itself and its programs, whoever's it is: never in a picture
const ALWAYS_HIDDEN = ['.widget.disks', '.meter-alert']

/** This computer's own words, read now and written nowhere: who works here and what the machine and its drives are called. */
function ownWords() {
  const ask = (program, args) => {
    try {
      return execFileSync(program, args, { cwd: repo, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] })
    } catch {
      return ''
    }
  }
  const name = ask('git', ['config', 'user.name']).trim()
  const drives = ask('powershell', ['-NoProfile', '-Command', 'Get-Volume | ForEach-Object FileSystemLabel']).split(/\r?\n/)
  return [name, ...name.split(/\s+/), ask('git', ['config', 'user.email']).trim(), process.env.COMPUTERNAME ?? '', ...drives].map((w) => w.trim()).filter(Boolean)
}

// ---------- a member's hand ----------

const q = JSON.stringify
const spot = (at) => `(() => { const el = [...document.querySelectorAll(${q(at)})].find((e) => e.getClientRects().length); if (!el) return null; el.scrollIntoView({ block: 'nearest', inline: 'nearest' }); const r = el.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 } })()`

async function find(page, at, limit = 8000) {
  const until = Date.now() + limit
  do {
    const found = await page.evaluate(spot(at))
    if (found) return found
    await wait(150)
  } while (Date.now() < until)
  throw new Error(`Nothing on the screen answers to ${at}`)
}

const mouse = (page, type, at, more = {}) => page.send('Input.dispatchMouseEvent', { type, ...at, ...more })
async function hover(page, at) {
  await mouse(page, 'mouseMoved', await find(page, at))
}
async function click(page, at) {
  const here = await find(page, at)
  await mouse(page, 'mouseMoved', here)
  await mouse(page, 'mousePressed', here, { button: 'left', clickCount: 1 })
  await mouse(page, 'mouseReleased', here, { button: 'left', clickCount: 1 })
}
const KEYS = { Escape: 27, Enter: 13, Tab: 9 }
async function key(page, name) {
  const pressed = { key: name, code: name, windowsVirtualKeyCode: KEYS[name] }
  // a button takes Enter only with its character
  await page.send('Input.dispatchKeyEvent', { type: 'keyDown', ...pressed, ...(name === 'Enter' ? { text: '\r' } : {}) })
  await page.send('Input.dispatchKeyEvent', { type: 'keyUp', ...pressed })
}

/** Back to HOME with nothing open over it, so no picture depends on the one before. */
async function rest(page) {
  for (let i = 0; i < 3; i++) await key(page, 'Escape')
  await unmark(page)
  await mouse(page, 'mouseMoved', { x: 2, y: 860 })
  await room(page, 'home')
}

/** A room opened as a member opens it, and seen to be open: a press that missed is made again. */
async function room(page, id) {
  const shows = () => page.evaluate("document.querySelector('.tab.active')?.dataset.tab ?? ''")
  for (let tries = 0; tries < 3; tries++) {
    if (await page.evaluate(`!!document.querySelector(${q(`.tab[data-tab='${id}']`)})`)) await click(page, `.tab[data-tab='${id}']`)
    else {
      if ((await shows()) !== 'launcher') await click(page, ".tab[data-tab='launcher']")
      await click(page, `[data-room='${id}'] .open`)
    }
    for (let i = 0; i < 20; i++) {
      if ((await shows()) === id) return wait(900)
      await wait(150)
    }
  }
  throw new Error(`The room ${id} did not open.`)
}

async function settings(page, id) {
  const section = SETTINGS_SECTIONS.find((s) => s.pages.some((p) => p.id === id))
  if (!section) throw new Error(`Settings has no page ${id}`)
  if (!(await page.evaluate("!!document.querySelector('.settings-frame')"))) await click(page, ".top-bar button[aria-label='Settings']")
  await click(page, `[data-section='${section.id}']`)
  if (section.pages.length > 1) await click(page, `[data-page='${id}']`)
  await wait(500)
}

/** An invented receipt, waiting in FINANCE as the companion leaves one. Filed once: a second time it is there already. */
function receipt(at) {
  const picture = join(at.memory, 'inbox', 'pictures', 'receipt.webp')
  mkdirSync(dirname(picture), { recursive: true })
  copyFileSync(join(repo, 'scripts', 'manual', 'receipt.webp'), picture)
  const said = door(at, ['finance', 'propose', '--shop', 'Moonlight Cafe', '--total', '22.50', '--currency', 'MYR', '--date', new Date().toLocaleDateString('en-CA'), '--category', 'food', '--last4', '1234', '--picture', picture])
  if (!/proposed/.test(said)) throw new Error(`the receipt was not filed: ${said}`)
}

/** Two invented changes, waiting on the Dreams page as a dream leaves them. One that waits already stays as it is. */
function dream(at) {
  const { sections, changes } = JSON.parse(readFileSync(join(repo, 'scripts', 'manual', 'dream.json'), 'utf8'))
  const file = join(at.temp, 'dream.txt')
  const say = (words, more) => {
    writeFileSync(file, words)
    return door(at, [...more, '--file', file])
  }
  for (const [name, words] of Object.entries(sections)) say(words, ['session', 'set', '--section', name])
  const said = say(JSON.stringify(changes), ['dream', 'propose'])
  if (!/proposed|already waits/.test(said)) throw new Error(`the dream was not taken: ${said}`)
}

/** An invented song for the MUSIC card: three minutes of soft notes made here, so no picture carries anyone's music. */
function song(at) {
  const album = join(at.memory, 'music', 'rins-first-songs')
  const file = join(album, '01-paper-lanterns.wav')
  if (existsSync(file)) return
  mkdirSync(album, { recursive: true })
  const [rate, seconds] = [8000, 184]
  const wav = Buffer.alloc(44 + rate * seconds * 2)
  wav.write('RIFF', 0)
  wav.writeUInt32LE(wav.length - 8, 4)
  wav.write('WAVEfmt ', 8)
  for (const [value, place, size] of [[16, 16, 4], [1, 20, 2], [1, 22, 2], [rate, 24, 4], [rate * 2, 28, 4], [2, 32, 2], [16, 34, 2]]) wav.writeUIntLE(value, place, size)
  wav.write('data', 36)
  wav.writeUInt32LE(rate * seconds * 2, 40)
  const notes = [262, 330, 392, 523, 440, 392, 330, 294]
  for (let i = 0; i < rate * seconds; i++) {
    const t = i / rate
    const near = 1 - (t % 0.5) * 1.6
    const tone = [1, 2, 3, 5].reduce((sum, k) => sum + Math.sin(2 * Math.PI * notes[Math.floor(t * 2) % 8] * k * t) / k, 0)
    wav.writeInt16LE(Math.round(tone * Math.max(0, near) * 9000), 44 + i * 2)
  }
  writeFileSync(file, wav)
  writeFileSync(join(album, 'album.json'), JSON.stringify({ title: "Rin's First Songs" }))
  writeFileSync(join(album, '01-paper-lanterns.song.json'.slice(3)), JSON.stringify({ title: 'Paper Lanterns', track: 1, lyrics: '[Verse]\nThe lanterns wake along the shore\nand the river keeps the light' }))
  copyFileSync(join(repo, 'src', 'themes', 'lantern-falls', 'wallpaper.jpg'), join(album, 'cover.jpg'))
}

async function take({ page, at }, step) {
  const [[does, on]] = Object.entries(step)
  if (does === 'room') return room(page, on)
  if (does === 'settings') return settings(page, on)
  if (does === 'click') return click(page, on)
  if (does === 'hover') return hover(page, on)
  if (does === 'key') return key(page, on)
  if (does === 'type') return page.send('Input.insertText', { text: on })
  if (does === 'receipt') return receipt(at)
  if (does === 'dream') return dream(at)
  if (does === 'song') return song(at)
  // invented reports with what became of them; the practice Castle itself sends none
  if (does === 'reports') return copyFileSync(join(repo, 'scripts', 'manual', 'reports.json'), join(at.settings, 'reports.json'))
  // one of Castle's own commands, to begin from the same place each time. One that finds nothing to do says so, and
  // the step after it shows whether the place is right.
  if (does === 'ask') return page.evaluate(`window.__TAURI_INTERNALS__.invoke(${q(on)}).then(() => 1, () => 0)`)
  // an install may take its minutes
  return typeof on === 'number' ? wait(on) : find(page, on, 180000)
}

// ---------- the picture ----------

const RINGS = (marks) => `(() => {
  for (const m of ${q(marks)}) {
    const el = [...document.querySelectorAll(m.at)].find((e) => e.getClientRects().length)
    if (!el) return m.at
    const r = el.getBoundingClientRect(), p = m.pad ?? 5
    const ring = document.createElement('div')
    ring.className = 'manual-ring'
    Object.assign(ring.style, { position: 'fixed', left: r.left - p + 'px', top: r.top - p + 'px', width: r.width + 2 * p + 'px', height: r.height + 2 * p + 'px', boxSizing: 'border-box', border: m.now ? '3px solid #ffd166' : '0', borderRadius: (m.round ?? 12) + 'px', boxShadow: m.now ? '0 0 18px #ffd166aa' : 'none', zIndex: 2147483000, pointerEvents: 'none' })
    const n = document.createElement('span')
    n.textContent = m.n
    Object.assign(n.style, { position: 'absolute', [m.left ? 'left' : 'right']: '-14px', [m.low ? 'bottom' : 'top']: '-14px', width: '28px', height: '28px', borderRadius: '50%', display: 'grid', placeItems: 'center', font: '700 15px Segoe UI, sans-serif', background: m.now ? '#ffd166' : '#0b1230', color: m.now ? '#1a1400' : '#ffd166', border: '2px solid #ffd166' })
    ring.append(n)
    document.body.append(ring)
  }
  return ''
})()`

// Castle's own page refuses a <style> it did not bring (its CSP), so the rule goes in as a sheet of its own. Answers
// with what is still to be seen of the list: nothing, or the picture is not taken.
const HIDE = (list) => `(() => {
  const sheet = new CSSStyleSheet()
  sheet.replaceSync(${q(`${list.flatMap((l) => [l, `${l} *`]).join(', ')} { visibility: hidden !important; transition: none !important }`)})
  document.adoptedStyleSheets = [sheet]
  return [...document.querySelectorAll(${q(list.join(', '))})].filter((e) => getComputedStyle(e).visibility !== 'hidden').length
})()`

/** Every word on the page as a reader could see it, attributes and fields too; the practice folder said as the invented member's own. */
const WORDS = (home) => `(() => {
  const real = ${q(home)}, shown = ${q(SHOWN_HOME)}
  const said = (t) => t.split(real).join(shown).split(real.replaceAll('\\\\', '/')).join(shown.replaceAll('\\\\', '/'))
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
  while (walk.nextNode()) { const t = walk.currentNode; if (said(t.data) !== t.data) t.data = said(t.data) }
  const more = []
  for (const el of document.body.querySelectorAll('*')) {
    if (!el.getClientRects().length || getComputedStyle(el).visibility === 'hidden') continue
    for (const a of ['title', 'placeholder', 'alt']) if (el.getAttribute(a)) { const now = said(el.getAttribute(a)); if (now !== el.getAttribute(a)) el.setAttribute(a, now); more.push(now) }
    if ('value' in el && typeof el.value === 'string' && el.type !== 'password') { if (said(el.value) !== el.value) el.value = said(el.value); more.push(el.value) }
  }
  return document.body.innerText + '\\n' + more.join('\\n')
})()`

async function shoot(castle, shot, own) {
  const { page, at } = castle
  await wait(shot.settle ?? 500)
  if (await page.evaluate(HIDE([...ALWAYS_HIDDEN, ...(shot.hide ?? [])]))) throw new Error('refused, what must be hidden is still to be seen')
  const seen = privateIn(await page.evaluate(WORDS(at.home)), own)
  if (seen.length) throw new Error(`refused, it shows ${seen.map((s) => `${s.what} ("${s.line.slice(0, 60)}")`).join('; ')}`)
  const missing = await page.evaluate(RINGS(shot.marks ?? []))
  if (missing) throw new Error(`nothing to ring at ${missing}`)
  await wait(150)
  let bytes
  for (const quality of QUALITIES) {
    const { data } = await page.send('Page.captureScreenshot', { format: 'webp', quality, clip: { ...SHOWN, ...shot.clip, scale: 1 } })
    bytes = Buffer.from(data, 'base64')
    if (bytes.length <= HEAVIEST) break
  }
  if (bytes.length > HEAVIEST) throw new Error(`${Math.round(bytes.length / 1024)} KB, too heavy`)
  writeFileSync(join(folder, `${shot.id}.webp`), bytes)
  return Math.round(bytes.length / 1024)
}

const unmark = (page) => page.evaluate("document.adoptedStyleSheets = []; document.querySelectorAll('.manual-ring').forEach((e) => e.remove())")

const ROOT = process.argv.includes('--root') ? process.argv[process.argv.indexOf('--root') + 1] : ''

/** One Castle, opened, sized, and closed again whatever happens. */
async function during(how, work) {
  const castle = await open(ROOT ? { ...how, root: ROOT } : how)
  try {
    await ready(castle.page)
    await castle.page.send('Emulation.setDeviceMetricsOverride', { ...SIZE, deviceScaleFactor: 1, mobile: false })
    await wait(2000)
    await work(castle)
  } finally {
    await castle.stop()
  }
}

// ---------- the names of everything that can be pressed ----------

/** The rooms' names as the top bar writes them (App.vue's own list). */
const tabLabels = () => [...source('src/App.vue').split('const allTabs = [')[1].split('\n]')[0].matchAll(/label: '([^']+)'/g)].map((m) => m[1])

// what is no feature: this computer's own programs and variables, the people in the credits, and THEME's small sample
// of PROFILE
const NOT_NAMED = '.apps .grid, .env-list, .contributors, .profile-preview'

const NAMES = (inside) => `(() => {
  const out = []
  for (const box of document.querySelectorAll(${q(inside)})) for (const el of box.querySelectorAll('button, a[href], input, select, textarea, summary, [role=button], [role=switch], [role=tab], [role=checkbox]')) {
    if (!el.getClientRects().length || getComputedStyle(el).visibility === 'hidden' || el.closest(${q(NOT_NAMED)})) continue
    const label = el.labels?.[0]?.innerText
    // a card is called by its name, not by every word on it
    out.push(el.getAttribute('aria-label') || label || el.querySelector('.power-name, .tool-card strong, :scope > strong')?.innerText || el.innerText || el.getAttribute('placeholder') || el.title || '')
  }
  return out
})()`

// `each`: what is said of every room, card or reminder alike is one name ("Mark done: …")
async function features(castle, only, { data = [], each: more = [] }) {
  const each = [...new Set([...tabLabels(), ...WIDGETS.map((w) => w.name), 'Lyra', ...more])]
  const { page } = castle
  const kept = json('features.json', { rooms: {}, settings: {} })
  await rest(page)
  await click(page, ".tab[data-tab='launcher']")
  await wait(600)
  const rooms = ['home', ...(await page.evaluate("[...document.querySelectorAll('[data-room]')].map((e) => e.dataset.room)"))].filter((r, i, all) => all.indexOf(r) === i)
  // these two open the BROWSER's own window, which holds the web's pages
  for (const id of rooms.filter((r) => !['browser', 'artifacts'].includes(r) && (!only || only.includes(r)))) {
    await rest(page)
    await room(page, id)
    await wait(900)
    // HOME stays in the page behind a room, hidden: only what shows is named
    kept.rooms[id] = featureNames(await page.evaluate(NAMES('main')), data, each)
    console.log(`${id}: ${kept.rooms[id].length} names`)
  }
  for (const id of SETTINGS_SECTIONS.flatMap((s) => s.pages.map((p) => p.id)).filter((p) => !only || only.includes(`settings-${p}`))) {
    await rest(page)
    await settings(page, id)
    await wait(400)
    kept.settings[id] = featureNames(await page.evaluate(NAMES('#settings-panel')), data, each)
    console.log(`settings-${id}: ${kept.settings[id].length} names`)
  }
  keep('features.json', kept)
}

// ---------- the command ----------

async function main(args) {
  const list = args.includes('--only') ? args[args.indexOf('--only') + 1]?.split(',') : null
  const all = json('shots.json', {})
  const problems = shotProblems(all)
  if (problems.length) throw new Error(problems.join('\n'))
  const lock = json('shots.lock.json', {})
  const changed = args.includes('--changed') ? oldShots(all.shots, lock, source) : null
  const wanted = all.shots.filter((s) => (!list || list.includes(s.id)) && (!changed || changed.includes(s.id)))
  if (!args.includes('--features') && !wanted.length) return console.log('Every picture is as its screen is now.')
  const before = ownCastle()
  const own = ownWords()
  const failed = []
  const one = async (castle, shot) => {
    console.log(`${shot.id}: ${await shoot(castle, shot, own)} KB`)
    lock[shot.id] = screenPrint(shot, source)
  }
  if (args.includes('--features')) await during({ posed: all.settings }, (castle) => features(castle, list, all))
  else {
    for (const git of [false, true]) {
      const usual = wanted.filter((s) => (git ? s.castle === 'git' : !s.castle))
      if (!usual.length) continue
      await during({ posed: all.settings, git }, async (castle) => {
        for (const shot of usual) {
          try {
            await rest(castle.page)
            for (const step of shot.steps ?? []) await take(castle, step)
            await one(castle, shot)
          } catch (reason) {
            failed.push(`${shot.id}: ${reason.message}`)
          }
        }
      })
    }
    // a first run goes one way only: every step of it is walked, and the pictures wanted are taken on the way
    const first = all.shots.filter((s) => s.castle === 'first')
    if (wanted.some((s) => s.castle === 'first'))
      await during({ first: true }, async (castle) => {
        for (const shot of first) {
          await unmark(castle.page)
          for (const step of shot.steps ?? []) await take(castle, step)
          if (wanted.includes(shot)) await one(castle, shot)
        }
      }).catch((reason) => failed.push(`The first run stopped: ${reason.message}`))
    keep('shots.lock.json', Object.fromEntries(all.shots.filter((s) => lock[s.id]).map((s) => [s.id, lock[s.id]])))
  }
  const mine = touched(before, ownCastle())
  if (mine.length) failed.push(`Your own Castle changed meanwhile: ${mine.join(', ')}. (It does so by itself while it is open.)`)
  if (failed.length) throw new Error(failed.join('\n'))
}

main(process.argv.slice(2)).then(
  () => process.exit(0),
  (reason) => {
    console.error(reason.message)
    process.exit(1)
  },
)
