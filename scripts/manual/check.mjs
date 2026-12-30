// npm run manual:check                 the pictures, the rooms' pages, the names a written chapter must say
// npm run manual:check -- --release    before a version: also every new thing in the changelog has its place in the
//                                      manual, and no picture is older than its screen
// node scripts/manual/check.mjs --pull <base>    a pull request: a changed screen changes the manual too. PR_BODY and
//                                      PR_NUMBER come from the workflow; the description is only read, never run.
//
// Every update carries its manual (Kiyo's rule, Dec 27 2026). It refuses with the names of what is missing and what to
// do about each. The rules themselves: rules.mjs.
import { execFileSync } from 'node:child_process'
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { chapterProblems, coverProblems, pictureProblems, pullProblems } from './rules.mjs'
import { oldShots, shotProblems } from './tools.mjs'

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..')
const folder = join(repo, 'docs', 'manual')
const read = (file) => (existsSync(join(repo, file)) ? readFileSync(join(repo, file), 'utf8') : null)
const json = (name, none) => JSON.parse(read(`docs/manual/${name}`) ?? JSON.stringify(none))

/** What is wrong with the manual as it stands, and the rooms whose chapter waits to be written. */
export function checkManual({ release = false } = {}) {
  const guide = read('docs/user-guide.md')
  const list = json('shots.json', { shots: [] })
  const features = json('features.json', { rooms: {} })
  const app = read('src/App.vue')
  const rooms = [...app.slice(app.indexOf('const allTabs = ['), app.indexOf('// dev only: ?tab=')).matchAll(/\{ id: '([a-z]+)', label:/g)].map((m) => m[1]).filter((r) => r !== 'company')
  const files = Object.fromEntries(readdirSync(folder).filter((f) => !f.endsWith('.json')).map((f) => [f, statSync(join(folder, f)).size]))
  const chapters = chapterProblems(guide, rooms, features.rooms, list.written ?? [])
  const problems = [...pictureProblems(guide, files), ...shotProblems(list), ...chapters.problems]
  if (release) {
    problems.push(...coverProblems(read('CHANGELOG.md'), json('covered.json', []), guide))
    const old = oldShots(list.shots, json('shots.lock.json', {}), read)
    if (old.length) problems.push(`Older than their screen: ${old.join(', ')}. Take them again: npm run manual:build, then npm run manual:shots -- --changed`)
  }
  return { problems, waiting: chapters.waiting }
}

function main(args) {
  if (args.includes('--pull')) {
    const base = args[args.indexOf('--pull') + 1]
    if (!/^[0-9a-f]{7,40}$|^origin\/[\w./-]+$/.test(base ?? '')) throw new Error('Name the base commit: --pull <base>')
    const files = execFileSync('git', ['diff', '--name-only', `${base}...HEAD`], { cwd: repo, encoding: 'utf8' }).split('\n').filter(Boolean)
    return { problems: pullProblems({ files, body: process.env.PR_BODY, number: Number(process.env.PR_NUMBER) || undefined }), waiting: [] }
  }
  return checkManual({ release: args.includes('--release') })
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { problems, waiting } = main(process.argv.slice(2))
  if (waiting.length) console.log(`Still in the old form, not checked name by name: ${waiting.join(', ')}.`)
  for (const p of problems) console.error(`- ${p}`)
  console.log(problems.length ? 'The manual is not ready.' : 'The manual is in step.')
  process.exit(problems.length ? 1 : 0)
}
