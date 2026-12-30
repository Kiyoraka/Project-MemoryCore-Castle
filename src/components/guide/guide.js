// The user guide (docs/user-guide.md) read into what the GUIDE sheet shows. One file serves GitHub and Castle, so
// this only reads it. Pure, tested.
//
// Beside plain markdown it knows three shapes:
//   1. **Press APPS.**                       a numbered list whose steps say what appears is a walkthrough
//      - **What to press:** ...
//      - **What appears:** ...
//      - **If it does not:** ...
//      ![what the picture shows](manual/apps-1.webp)
//   | Nr | Name | What it does | How to |    a table that starts with Nr is a room's every-feature table
//   ![what it shows](manual/x.webp)          a picture on a line of its own

const STEP = /^(\d+)\.\s+(.*)$/
const PICTURE = /^\s*!\[([^\]]*)\]\(([^)\s]+)\)\s*$/
const PART = /^\s+[-*]\s+\*\*(What to press|What appears|If it does not):\*\*\s*(.*)$/
const PARTS = { 'What to press': 'press', 'What appears': 'appears', 'If it does not': 'otherwise' }
const FEATURES = /^\|\s*Nr\s*\|/i

/** A heading's anchor, as GitHub makes it. */
export function slugOf(heading) {
  return heading
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, '')
    .replace(/\s/g, '-')
}

/** Words without their markdown marks. */
export function plain(text) {
  return String(text ?? '')
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
    .replace(/[*`]/g, '')
    .trim()
}

const cells = (line) => line.trim().replace(/^\||\|$/g, '').split(/(?<!\\)\|/).map((c) => c.trim())

// The list that starts at `from`, up to the first line that belongs to nothing in it.
function listEnd(lines, from) {
  let end = from
  for (let i = from; i < lines.length; i += 1) {
    if (STEP.test(lines[i]) || (/^\s+\S/.test(lines[i]) && i > from)) end = i + 1
    else if (lines[i].trim()) break
  }
  return end
}

function readSteps(lines) {
  const steps = []
  for (const line of lines) {
    const step = line.match(STEP)
    if (step) {
      steps.push({ title: plain(step[2]).replace(/\.$/, ''), press: '', appears: '', otherwise: '', picture: null })
      continue
    }
    const now = steps.at(-1)
    const part = line.match(PART)
    const picture = line.match(PICTURE)
    if (part) now[PARTS[part[1]]] = part[2]
    else if (picture) now.picture = { alt: picture[1], src: picture[2] }
  }
  return steps
}

// what a line begins when it is not the rest of the one before: a list's row, a table, a quote, a heading, a fence
const BEGINS = /^\s*(?:[-*+]\s|\d+\.\s|[|>]|#{1,6}\s|```|-{3,}\s*$)/

/** Words wrapped in the file at some width, each paragraph and each row on one line of its own; what is fenced stays. */
export function unwrap(text) {
  const out = []
  let fenced = false
  for (const line of text.split('\n')) {
    const fence = /^\s*```/.test(line)
    const before = out.at(-1)
    const joins = !fenced && !fence && line.trim() && before?.trim() && !BEGINS.test(line) && !/^\s*(?:[|>]|#{1,6}\s|```|-{3,}\s*$)/.test(before)
    if (joins) out[out.length - 1] = `${before.trimEnd()} ${line.trim()}`
    else out.push(line)
    if (fence) fenced = !fenced
  }
  return out.join('\n')
}

/** A section's lines as parts: { kind: 'text' | 'steps' | 'features' | 'picture', ... }. */
export function partsOf(lines) {
  const out = []
  let text = []
  const close = () => {
    const words = text.join('\n').trim()
    if (words && !/^-{3,}$/.test(words)) out.push({ kind: 'text', text: unwrap(words.replace(/\n+-{3,}$/, '')) })
    text = []
  }
  for (let i = 0; i < lines.length; i += 1) {
    const picture = lines[i].match(PICTURE)
    if (STEP.test(lines[i])) {
      const end = listEnd(lines, i)
      const list = lines.slice(i, end)
      if (list.some((l) => PART.test(l))) {
        close()
        out.push({ kind: 'steps', steps: readSteps(list) })
      } else text.push(...list)
      i = end - 1
    } else if (FEATURES.test(lines[i])) {
      close()
      const rows = []
      for (i += 2; i < lines.length && lines[i].trim().startsWith('|'); i += 1) {
        const [nr, name, does, how] = cells(lines[i])
        rows.push({ nr, name, does, how: how ?? '' })
      }
      i -= 1
      out.push({ kind: 'features', rows })
    } else if (picture) {
      close()
      out.push({ kind: 'picture', alt: picture[1], src: picture[2] })
    } else text.push(lines[i])
  }
  close()
  return out
}

/** The guide as chapters: [{ id, number, title, sections: [{ id, title, parts, words }] }]. */
export function readGuide(text) {
  const chapters = []
  let section = null
  let fenced = false
  const open = (title, id) => {
    section = { id, title, lines: [] }
    chapters.at(-1).sections.push(section)
  }
  for (const line of String(text ?? '').replace(/\r/g, '').split('\n')) {
    if (/^\s*```/.test(line)) fenced = !fenced
    const head = !fenced && line.match(/^(##|###)\s+(.*?)\s*$/)
    if (head?.[1] === '##') {
      const named = head[2].match(/^(\d+)\.\s+(.*)$/)
      chapters.push({ id: slugOf(head[2]), number: named ? Number(named[1]) : null, title: named ? named[2] : head[2], sections: [] })
      open(chapters.at(-1).title, chapters.at(-1).id)
    } else if (head && chapters.length) open(head[2], slugOf(head[2]))
    else section?.lines.push(line)
  }
  return chapters
    .filter((c) => c.title !== 'Contents')
    .map((c) => ({
      ...c,
      sections: c.sections
        .map(({ id, title, lines }) => ({ id, title, parts: partsOf(lines), words: plain(lines.join(' ')).toLowerCase() }))
        // a chapter that begins with a heading has no words of its own above it
        .filter((s) => s.parts.length),
    }))
}

/** Every section in reading order, each with its chapter. */
export const pagesOf = (chapters) => chapters.flatMap((chapter) => chapter.sections.map((section) => ({ chapter, section })))

/** Where a link inside the guide lands ('#5-backing-up-your-memory'), or null. */
export function findPage(chapters, anchor) {
  const id = decodeURIComponent(String(anchor ?? '').replace(/^#/, ''))
  const pages = pagesOf(chapters)
  return pages.find((p) => p.section.id === id) ?? pages.find((p) => p.chapter.id === id) ?? null
}

/** The sections that hold every typed word: those with it in their name first. */
export function searchGuide(chapters, query, most = 40) {
  const words = String(query ?? '').toLowerCase().split(/\s+/).filter(Boolean)
  if (!words.length) return []
  const all = (text) => words.every((w) => text.includes(w))
  const rank = ({ chapter, section }) => {
    if (all(section.title.toLowerCase())) return 0
    if (section.parts.some((p) => p.kind === 'features' && p.rows.some((r) => all(plain(r.name).toLowerCase())))) return 1
    if (all(`${chapter.title} ${section.title}`.toLowerCase())) return 2
    return all(section.words) ? 3 : null
  }
  return pagesOf(chapters)
    .map((page) => ({ ...page, rank: rank(page) }))
    .filter((p) => p.rank !== null)
    .sort((a, b) => a.rank - b.rank)
    .slice(0, most)
}

// The section each room opens on. A room with no words of its own yet is not here: the guide then opens at its start.
export const ROOM_PAGE = {
  home: '6-home', launcher: 'apps', apps: 'desktop', theme: '7-themes', diary: 'diary', projects: 'projects', library: 'library',
  studio: '9-studio', appearance: '10-appearance', story: '11-story', world: '12-world', chat: '13-chat-room', myprofile: '15-my-profile', dev: '16-dev',
  market: '17-market', messaging: '19-messaging', finance: '20-finance', browser: '21-the-browser', artifacts: '21-the-browser', worldsmith: '22-worldsmith',
  scriptorium: '23-scriptorium', photo: '24-photo', music: '25-music-studio', command: '26-command', automations: '27-automations', calendar: '28-calendar',
}

// Each chapter's picture in the list: a room's own icon.
export const CHAPTER_ICON = {
  1: 'launcher', 2: 'chat', 3: 'automations', 4: 'home', 5: 'projects', 6: 'home', 7: 'theme', 8: 'apps', 9: 'studio', 10: 'appearance', 11: 'story', 12: 'world', 13: 'chat', 14: 'artifacts',
  15: 'myprofile', 16: 'dev', 17: 'market', 18: 'worldsmith', 19: 'messaging', 20: 'finance', 21: 'browser', 22: 'worldsmith', 23: 'scriptorium', 24: 'photo', 25: 'music', 26: 'command', 27: 'automations', 28: 'calendar', 29: 'worldsmith',
}
