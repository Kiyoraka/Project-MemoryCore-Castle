// What the manual must hold, as plain functions (check.mjs asks them, rules.test.mjs tests them): its pictures, a page
// for every room, the names of what a written chapter's room shows, and a place for every new thing in the changelog.
import { findPage, readGuide, ROOM_PAGE } from '../../src/components/guide/guide.js'

export const HEAVIEST = 150 * 1024
/** Pull requests up to this one came before the rule; their manual was written when they were merged. */
export const RULE_SINCE = 250

const LINE = /^- (.+)$/
/** A changelog line that brings no new thing to press or to know: a repair, or one for builders. */
const NO_NEWS = /^(fixed|security|for builders)\b/i

/** The pictures: each one the guide names is there, a WebP and not too heavy, and none lies unused. `files` is `{ name: bytes }`. */
export function pictureProblems(text, files) {
  const named = [...new Set([...text.matchAll(/!\[[^\]]*\]\(manual\/([^)\s]+)\)/g)].map((m) => m[1]))]
  const problems = named.flatMap((name) => {
    if (!name.endsWith('.webp')) return [`docs/manual/${name}: pictures are WebP only.`]
    if (!(name in files)) return [`docs/manual/${name} is named in the guide and not there. Take it: npm run manual:shots -- --only ${name.slice(0, -5)}`]
    if (files[name] > HEAVIEST) return [`docs/manual/${name} is ${Math.round(files[name] / 1024)} KB, more than ${HEAVIEST / 1024}.`]
    return []
  })
  for (const name of Object.keys(files)) if (!named.includes(name)) problems.push(`docs/manual/${name} is not shown anywhere in the guide.`)
  return problems
}

const flat = (text) => text.toLowerCase().replace(/[*`_]/g, '').replace(/[’‘]/g, "'").replace(/\s+/g, ' ')

/** Whether a chapter says a name: "Switch off …" by its words around the gap. */
export function says(chapterText, name) {
  const words = flat(chapterText)
  return flat(name).split('…').map((p) => p.replace(/^[\s:·-]+|[\s:·-]+$/g, '')).filter(Boolean).every((part) => words.includes(part))
}

/** A room without a page, and in a written room each name its chapter leaves out. `written` lists the rooms whose chapter is
 *  done; `waiting` answers with the others. */
export function chapterProblems(text, rooms, features, written) {
  const chapters = readGuide(text)
  const raw = text.replace(/\r/g, '').split(/^(?=## )/m)
  const problems = []
  const waiting = []
  for (const room of rooms) {
    const page = ROOM_PAGE[room] && findPage(chapters, ROOM_PAGE[room])
    if (!written.includes(room)) {
      waiting.push(room)
      continue
    }
    if (!page) {
      problems.push(`${room} has no page in the guide.`)
      continue
    }
    const head = page.chapter.number === null ? `## ${page.chapter.title}` : `## ${page.chapter.number}. ${page.chapter.title}`
    const chapter = raw.find((c) => c.startsWith(`${head}\n`)) ?? ''
    const left = (features[room] ?? []).filter((name) => !says(chapter, name))
    if (left.length) problems.push(`"${page.chapter.title}" does not say: ${left.join(' · ')}`)
  }
  return { problems, waiting }
}

/** The lines that bring something new: those waiting under "## Unreleased", and with none waiting the newest release's own
 *  (its version was just written, and the tag is checked once more before the build). */
export function newThings(changelog) {
  const sections = changelog.replace(/\r/g, '').split(/^## /m).slice(1)
  const section = sections.find((s) => s.split('\n').some((l) => LINE.test(l))) ?? ''
  return section.split('\n').map((l) => l.match(LINE)?.[1]).filter((l) => l && !NO_NEWS.test(l))
}

/** Every new thing has its place in the manual: docs/manual/covered.json names it by the first words of its line, with
 *  `guide` (an anchor that is there) or `notNeeded` (why). */
export function coverProblems(changelog, covered, text) {
  const chapters = readGuide(text)
  return newThings(changelog).flatMap((line) => {
    const short = line.length > 70 ? `${line.slice(0, 70)}…` : line
    const entry = covered.find((c) => c.line?.length >= 12 && line.startsWith(c.line))
    if (!entry) return [`Not in the manual yet: "${short}". Write it in docs/user-guide.md and name its place in docs/manual/covered.json.`]
    if (entry.guide) return findPage(chapters, entry.guide) ? [] : [`"${short}" points at ${entry.guide}, which is not in the guide.`]
    return (entry.notNeeded ?? '').trim().length >= 8 ? [] : [`"${short}" says neither where it is in the guide nor why it needs no place.`]
  })
}

const SCREEN = /^src\/.*\.vue$/
const MANUAL = /^docs\/(user-guide\.md|manual\/)/
export const NOT_NEEDED = /^\s*Manual:\s*not needed\s*[-–—:]\s*(\S.{7,})$/im

/** A pull request that changes a screen changes the manual too, or says why not. `body` is only ever read. */
export function pullProblems({ files, body = '', number = Infinity }) {
  const screens = files.filter((f) => SCREEN.test(f))
  if (number <= RULE_SINCE || !screens.length || files.some((f) => MANUAL.test(f)) || NOT_NEEDED.test(String(body ?? ''))) return []
  return [
    `This changes a screen (${screens.slice(0, 3).join(', ')}${screens.length > 3 ? ` and ${screens.length - 3} more` : ''}) and not the manual. ` +
      'Say it in docs/user-guide.md, or write a line in the description: "Manual: not needed - <why>".',
  ]
}
