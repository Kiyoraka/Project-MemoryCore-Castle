// DREAMS, the pure parts: what the companion proposes to tidy in its own memory, in the member's words
// (dream.rs keeps the changes; the member answers each one on the Dreams page).

const KINDS = ['replace', 'drop', 'merge', 'add']

/** A change's kind as its pill says it; one this Castle does not know is simply a change. */
export const kindWord = (kind) => (KINDS.includes(kind) ? kind : 'change')

/** The changes that wait and the ones already answered, in the order they came. */
export function splitChanges(changes) {
  const list = Array.isArray(changes) ? changes : []
  return { waiting: list.filter((c) => c.state === 'proposed'), decided: list.filter((c) => c.state !== 'proposed') }
}

/** The change the page shows: the one picked (answered or not), else the first that waits. */
export function shownChange(changes, id) {
  const list = Array.isArray(changes) ? changes : []
  return list.find((c) => c.id === id) ?? list.find((c) => c.state === 'proposed') ?? null
}

/** The buttons a change has: Accept and No while it waits, Undo once accepted, none after that. */
export function pressesOf(change) {
  if (change?.state === 'proposed') return ['accept', 'dismiss']
  if (change?.state === 'accepted') return ['undo']
  return []
}

/** "3 wait for you", as the DREAMS card and the page say it; '' until it is known. */
export function waitingWords(count) {
  if (count === null || count === undefined) return ''
  if (count === 0) return 'Nothing waits for you'
  return count === 1 ? '1 waits for you' : `${count} wait for you`
}

function dayWords(day) {
  const at = new Date(`${day}T00:00:00`)
  return Number.isNaN(at.getTime()) ? day : at.toLocaleDateString('en-US', { month: 'long', day: 'numeric', year: 'numeric' })
}

/** Where the proof is, in words. `diary:2026-11-30` and `section:Open threads` are the door's own. */
export function proofWords(proof) {
  const text = String(proof ?? '').trim()
  if (text.startsWith('diary:')) return `The diary of ${dayWords(text.slice(6))}`
  if (text.startsWith('section:')) return `The session memory itself, under "${text.slice(8).trim()}"`
  return text
}

/** What became of an answered change, in one sentence; '' while it waits. */
export function answerLine(change) {
  const at = change?.decidedAt ? ` (${change.decidedAt})` : ''
  if (change?.state === 'accepted') return `You accepted this${at}. Undo puts the old words back.`
  if (change?.state === 'dismissed') return `You said No to this${at}. The memory stayed as it was.`
  if (change?.state === 'undone') return `This was undone${at}. The old words stand.`
  return ''
}

/** Each line of `text`, marked when `other` does not hold it, so a long section shows what moves. */
function markedAgainst(text, other) {
  const left = new Map()
  for (const line of other) left.set(line, (left.get(line) ?? 0) + 1)
  return text.map((line) => {
    const there = left.get(line) ?? 0
    if (there) left.set(line, there - 1)
    return { text: line, moves: !there && line.trim() !== '' }
  })
}

/** WAS and BECOMES as lines: in WAS the ones that leave are marked, in BECOMES the ones that are new. */
export function sidesOf(change) {
  const lines = (text) => (text ? String(text).split('\n') : [])
  const was = lines(change?.was)
  const becomes = lines(change?.becomes)
  return { was: markedAgainst(was, becomes), becomes: markedAgainst(becomes, was) }
}

/** What a dream came to, from the core's lines (`DREAM proposed ...`, `DREAM refused ...`). */
export function dreamedWords(lines) {
  const count = (start) => (Array.isArray(lines) ? lines : []).filter((l) => String(l).startsWith(start)).length
  const kept = count('DREAM proposed')
  const refused = count('DREAM refused')
  const first = kept === 0 ? 'Nothing new to tidy this time.' : kept === 1 ? '1 new change waits for you.' : `${kept} new changes wait for you.`
  if (!refused) return first
  return `${first} ${refused} ${refused === 1 ? 'was' : 'were'} left out because Castle's checks did not pass.`
}
