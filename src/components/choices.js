// Reads a numbered choice menu from the bottom of the Log screen, the way Claude Code shows a
// permission prompt or a question:
//
//   Do you want to proceed?              "Finish the system" ... Which is it?
//   ❯ 1. Yes                               1. Plan it with me now
//     2. Yes, and don't ask again             I open plan mode: scope, stack ...   <- a description
//     3. No, and tell Claude what to do    ❯ 4. just put in the weekly board
//                                          ─────────────────────────────
//                                            5. Chat about this
//                                          Enter to select · Tab/Arrow keys to navigate · Esc to cancel
//
// The companion's ordinary numbered lists have no selection marker, so a menu needs one on an option line.
// This reads Claude Code's screen, which can change; when nothing is read, no buttons appear.

const BORDER = /[│┃║╭╮╰╯─━┌┐└┘]/g
const OPTION = /^(?:[❯›>]\s*)?(\d{1,2})[.)]\s+(.+?)\s*$/
const MARKED = /^[❯›>]\s*\d/
// The menu's last option must be this close to the bottom, counted in non-empty lines.
const NEAR_BOTTOM = 8
// How far up a menu (with its descriptions) may reach.
const MENU_ROWS = 40
// "Tell Claude what to change", "No, and tell Claude what to do", "Type something".
const TELL = /\btell claude\b|^type something\b/i
// The tab row of a multi-question form, never the question.
const TABS = /[←→]|[✓✔]\s*Submit/
// One tab of that row: its box (☒ / ■ / ✔ = answered) and its name.
const TAB = /([☐☒□■✔])\s*([^☐☒□■✔✓←→]+)/g
const ANSWERED = /[☒■✔]/
// How far above option 1 the question's paragraph may reach.
const QUESTION_ROWS = 12
// A line this much shorter than the paragraph's longest ends a block of its own (a hard line
// break, "Bash command" / "cargo test"); longer lines are one sentence wrapped by the terminal.
const WRAPPED = 0.7

function clean(line) {
  return line.replace(BORDER, ' ').trim()
}

function readTabs(line) {
  const tabs = []
  for (const [, box, name] of line.replace(/[✓✔]\s*Submit/, '').matchAll(TAB)) {
    const text = name.trim()
    if (text) tabs.push({ name: text, done: ANSWERED.test(box) })
  }
  return tabs
}

// The paragraph above option 1 (to a blank line, a rule or a form's tab row), as blocks of wrapped
// lines, and the tab row when one sits just above it.
function paragraphAbove(all, firstRaw) {
  const lines = []
  let i = firstRaw - 1
  while (i >= 0 && !all[i]) i -= 1
  for (; i >= 0 && lines.length < QUESTION_ROWS && all[i]; i -= 1) {
    if (TABS.test(all[i])) break
    lines.unshift(all[i])
  }
  // the tab row: right there, or one blank (or rule) further up
  let tabs = []
  for (let seen = 0; i >= 0 && seen < 2; i -= 1) {
    if (!all[i]) continue
    seen += 1
    if (TABS.test(all[i])) {
      tabs = readTabs(all[i])
      break
    }
  }
  const longest = Math.max(0, ...lines.map((line) => line.length))
  const blocks = []
  let block = []
  lines.forEach((line, n) => {
    block.push(line)
    if (n < lines.length - 1 && line.length < longest * WRAPPED) {
      blocks.push(block.join(' '))
      block = []
    }
  })
  if (block.length) blocks.push(block.join(' '))
  return { blocks, tabs }
}

// The question is the sentence ending at the paragraph's last "?" (wrapped over lines or not);
// everything else in the paragraph is its context - a parenthesis after it, the lines before it.
function splitQuestion(blocks) {
  const at = blocks.findLastIndex((text) => text.includes('?'))
  if (at < 0) return { question: '', context: blocks.join(' · ') }
  const text = blocks[at]
  const end = text.lastIndexOf('?')
  const start = Math.max(text.lastIndexOf('. ', end), text.lastIndexOf('? ', end - 1), text.lastIndexOf('! ', end)) + 1
  const question = text.slice(start, end + 1).trim()
  const context = [...blocks.slice(0, at), text.slice(0, start).trim(), text.slice(end + 1).trim(), ...blocks.slice(at + 1)]
    .filter(Boolean)
    .join(' · ')
  return { question, context }
}

// The option of a card that opens a text field for the member's own words ("Tell Claude what to
// change", "Type something."), or undefined. While it is up, Chat's box IS that option.
export const tellOf = (menu) => menu?.options.find((option) => option.tell)
// A question's own "Type something." is the member's own answer, not a change to the plan.
export const isOwnAnswer = (option) => /^type something\b/i.test(option?.label ?? '')
// A "No, and tell..." keeps its button: a plain no must stay one click; other free-text options
// are answered from the box instead.
export const hidesTell = (option) => !!option.tell && !/^no\b/i.test(option.label)

// The folder-trust question Claude Code asks the first time it opens a folder (a new DEV tab sat
// silent in Chat because the question was only in the Log). Its options carry no numbers - "No, exit" / "❯ Yes, I trust this
// folder" - so each gets the keys that reach it from the marked one: arrows, then Enter.
// So does its warning about bypass mode, asked at each start where the member's personal settings are not read.
const BYPASS = 'Claude Code will not ask before it runs commands that may do harm. It is meant for a sandbox with limited internet access. By accepting, you take responsibility for what it does. More: https://code.claude.com/docs/en/security'
const UP = '\x1b[A'
const DOWN = '\x1b[B'
function readTrust(all, raw, rows) {
  const bypass = /running in bypass permissions mode/i.test(rows.join(' ')) // a narrow Log wraps the words
  const yes = bypass ? /^[❯›>]?\s*yes,?\s+i accept\b/i : /^[❯›>]?\s*yes,?\s+i trust this (folder|repository|project)\b/i
  const at = rows.findLastIndex((row) => yes.test(row))
  if (at < 0 || at < rows.length - NEAR_BOTTOM) return null
  // the option block: the rows around it that are short lines with no sentence end, up to 4
  let first = at
  let last = at
  while (first > 0 && at - first < 3 && /^[❯›>]?\s*(yes|no)\b/i.test(rows[first - 1])) first -= 1
  while (last < rows.length - 1 && last - at < 3 && /^[❯›>]?\s*(yes|no)\b/i.test(rows[last + 1])) last += 1
  const block = rows.slice(first, last + 1)
  const marked = block.findIndex((row) => MARKED_ANY.test(row))
  if (marked < 0 || block.length < 2) return null
  const options = block.map((row, n) => {
    const steps = n - marked
    const keys = (steps > 0 ? DOWN.repeat(steps) : UP.repeat(-steps)) + '\r'
    return { number: n + 1, label: row.replace(MARKED_ANY, '').trim(), keys }
  })
  if (bypass) return { trust: true, question: 'Run in Bypass Permissions mode?', context: BYPASS, options }
  // the question sits a few paragraphs up (the folder and "Security guide" come between)
  const asked = rows.slice(Math.max(0, first - QUESTION_ROWS), first).findLast((row) => row.includes('?'))
  const { question } = splitQuestion(asked ? [asked] : [])
  const folder = rows.slice(Math.max(0, first - QUESTION_ROWS), first).find((row) => /^[A-Za-z]:[\\/]|^\//.test(row))
  // `trust`: words sent now would press Enter on whichever answer is marked, so Chat sends none
  return { trust: true, question: question || 'Do you trust this folder?', ...(folder ? { context: folder } : {}), options }
}
const MARKED_ANY = /^[❯›>]\s*/

// Claude Code's own one-key prompts: the session survey ("Can Anthropic look at your session
// transcript ...?" / "y Tab: Yes   n: No   d: Don't ask again") and the quick rating ("1: Bad
// 2: Fine  3: Good  0: Dismiss"). One row of answers, each a single key and its label; the key itself answers.
const KEY_ANSWER = /^([0-9A-Za-z])(?: Tab)?:\s+(\S.*)$/
const BULLET = /^[•●⏺*·]\s*/
export function readKeyPrompt(rows) {
  const from = Math.max(0, rows.length - NEAR_BOTTOM)
  for (let at = rows.length - 1; at >= from; at -= 1) {
    const parts = rows[at].split(/\s{2,}/).map((part) => part.trim()).filter(Boolean)
    const answers = parts.map((part) => part.match(KEY_ANSWER))
    if (answers.length < 2 || answers.some((m) => !m)) continue
    // the question: the nearest row above that asks; the rows between are its context (the Learn more line)
    let asked = -1
    for (let i = at - 1; i >= Math.max(0, at - 4); i -= 1) {
      if (rows[i].trim().endsWith('?')) {
        asked = i
        break
      }
    }
    if (asked < 0) return null
    const context = rows.slice(asked + 1, at).join(' · ')
    return {
      question: rows[asked].replace(BULLET, '').trim(),
      ...(context ? { context } : {}),
      options: answers.map((m, n) => ({ number: n + 1, label: m[2].trim(), keys: m[1] })),
    }
  }
  return null
}

// A question that takes several answers: each option is a box,
// "[ ]" or "[✓]", a number toggles it, and an unnumbered "Submit" row under the boxes sends them -
// to the next tab of a form, or as the answer. The card had no way to reach that row.
const BOX = /^\[[ ✓✔xX×]\]\s/
const RIGHT = '\x1b[C'
function submitOf(options, markedAt, tabs) {
  const lastBox = options.findLastIndex((option) => BOX.test(option.label))
  if (lastBox < 0) return null
  // in a form the right arrow is the next tab (what Log takes); alone, the arrows walk from
  // the marked option to the row just under the last box, and Enter presses it
  if (tabs.length) return { label: 'Next →', keys: RIGHT }
  const steps = lastBox + 1 - Math.max(0, markedAt)
  return { label: 'Submit', keys: (steps > 0 ? DOWN.repeat(steps) : UP.repeat(-steps)) + '\r' }
}

// A question whose options carry pictures may show each picture beside the options, on the same
// rows, drawn with + and |: the row is cut where the picture's box begins, a row that is only the
// picture is dropped, and so is the line that says the picture was cut short.
const PREVIEW_EDGE = /\s{3,}[+|].*$/
const PREVIEW_ROW = /^[+|]|lines hidden/i
export function besidePreview(text) {
  const cut = (text ?? '').replace(PREVIEW_EDGE, '').trim()
  return PREVIEW_ROW.test(cut) ? '' : cut
}

// The focused option's picture in its frame: Claude Code draws it in a box (┌ │ └) to the right of
// the options. A waiting question has no record yet (it is written once it is answered), so the card
// reads the picture from here. The frame's corners sit past the options' column; a label never holds a │.
const FRAME_FROM = 8
const FRAME_ROWS = 45
const HIDDEN = /lines hidden/i

/**
 * The picture's frame among the screen's raw rows (pure): `{ top, bottom, text }` with the rows inside it, the frame
 * removed and the common indent trimmed (a "lines hidden" foot becomes a last "…"), or null when there is no frame.
 */
export function previewFrame(lines) {
  const raw = lines ?? []
  const from = Math.max(0, raw.length - FRAME_ROWS)
  let bottom = -1
  for (let i = raw.length - 1; i >= from; i -= 1) {
    if ((raw[i] ?? '').indexOf('└', FRAME_FROM) >= 0) {
      bottom = i
      break
    }
  }
  if (bottom < 0) return null
  let top = -1
  for (let i = bottom - 1; i >= from; i -= 1) {
    const row = raw[i] ?? ''
    const at = row.indexOf('┌', FRAME_FROM)
    if (at >= 0 && row.indexOf('┐', at) > at) {
      top = i
      break
    }
    if (row.indexOf('│', FRAME_FROM) < 0) return null
  }
  if (top < 0) return null
  const inner = raw.slice(top + 1, bottom).map((row) => {
    const left = row.indexOf('│', FRAME_FROM)
    const right = row.lastIndexOf('│')
    return (right > left ? row.slice(left + 1, right) : row.slice(left + 1)).replace(/\s+$/, '')
  })
  const indent = Math.min(...inner.filter((row) => row.trim()).map((row) => row.match(/^ */)[0].length), 99)
  const text = inner.map((row) => row.slice(Math.min(indent, row.match(/^ */)[0].length)))
  while (text.length && !text[text.length - 1].trim()) text.pop()
  if (HIDDEN.test(raw[bottom])) text.push('…')
  return text.length ? { top, bottom, text: text.join('\n') } : null
}

/**
 * The keys that move the cursor from the focused option to `number` in a pictured menu - arrows only, never Enter, so
 * Claude Code draws that option's picture and nothing is chosen. Empty when it is already focused. Pure.
 */
export function focusKeys(menu, number) {
  const steps = Number(number) - Number(menu?.markedNumber ?? 1)
  if (!Number.isInteger(steps) || steps === 0) return ''
  return steps > 0 ? DOWN.repeat(steps) : UP.repeat(-steps)
}

/** The screen's rows with the picture's frame cut away, so only the options' column is read (pure). */
function withoutFrame(lines, frame) {
  if (!frame) return lines
  return lines.map((row, i) => {
    if (i < frame.top || i > frame.bottom) return row
    const at = [row.indexOf('┌', FRAME_FROM), row.indexOf('│', FRAME_FROM), row.indexOf('└', FRAME_FROM)].filter((n) => n >= 0)
    return at.length ? row.slice(0, Math.min(...at)) : row
  })
}

const fold = (text) => (text ?? '').replace(/\s+/g, ' ').trim().toLowerCase()

// The question as the companion asked it, from the session's record: the screen gives the keys to
// press, the record gives each option whole - its label, its description and its picture. The record's
// question is the one whose options the screen's options begin with; its options are matched by number.
export function withRecord(menu, form) {
  if (!menu || !Array.isArray(form) || !form.length) return menu
  const fits = (q) =>
    Array.isArray(q?.options) &&
    q.options.length > 0 &&
    q.options.every((o, n) => {
      const shown = menu.options.find((option) => option.number === n + 1)
      const label = fold(o.label)
      return shown && label && (fold(shown.label).startsWith(label.slice(0, 24)) || label.startsWith(fold(shown.label).slice(0, 24)))
    })
  const asked = form.findLast((q) => fits(q) && fold(q.question) === fold(menu.question)) ?? form.findLast(fits)
  if (!asked) return menu
  const options = menu.options.map((option) => {
    const whole = asked.options[option.number - 1]
    if (!whole) return option
    return {
      ...option,
      label: whole.label,
      ...(whole.description ? { hint: whole.description } : {}),
      ...(whole.preview ? { preview: whole.preview } : {}),
    }
  })
  return { ...menu, question: asked.question || menu.question, options }
}

/** The newest question form in the session's record, or null (an entry of role "question" holds its JSON). */
export function newestForm(entries) {
  const entry = (entries ?? []).findLast((e) => e.role === 'question')
  if (!entry) return null
  try {
    const form = JSON.parse(entry.text)
    return Array.isArray(form) ? form : null
  } catch {
    return null
  }
}

export function readChoices(lines) {
  // the focused option's framed picture is read first and cut away, so the options' column reads clean
  const frame = previewFrame(lines)
  const all = withoutFrame(lines, frame).map(clean)
  const raw = []
  all.forEach((line, i) => line && raw.push(i))
  const rows = raw.map((i) => all[i])
  if (rows.length === 0) return null

  // The last option line near the bottom.
  let end = -1
  for (let i = rows.length - 1; i >= Math.max(0, rows.length - NEAR_BOTTOM); i -= 1) {
    if (OPTION.test(rows[i])) {
      end = i
      break
    }
  }
  if (end < 0) return readKeyPrompt(rows) ?? readTrust(all, raw, rows)

  // Walk up for the options counting down to 1; lines between them are their descriptions.
  const found = []
  let expected = Number(rows[end].match(OPTION)[1])
  for (let i = end; i >= 0 && i >= end - MENU_ROWS && expected >= 1; i -= 1) {
    const match = rows[i].match(OPTION)
    if (!match) continue
    if (Number(match[1]) !== expected) return null
    found.unshift({ index: i, number: expected, label: match[2] })
    expected -= 1
  }
  if (expected !== 0 || found.length < 2) return null

  const first = found[0].index
  if (!rows.slice(first, end + 1).some((row) => MARKED.test(row))) return null

  const multi = found.some((option) => BOX.test(option.label))
  const options = found.map((option, n) => {
    const next = n + 1 < found.length ? found[n + 1].index : end + 1
    let hint = n + 1 < found.length ? rows.slice(option.index + 1, next).map(besidePreview).filter(Boolean).join(' ').trim() : ''
    // the Submit row under the last box is a button of its own, never that option's description
    if (multi && BOX.test(option.label) && !BOX.test(found[n + 1]?.label ?? '')) hint = hint.replace(/\s*\bSubmit$/, '').trim()
    const label = besidePreview(option.label).replace(/\s*\(esc\)\s*$/i, '').trim()
    return {
      number: option.number,
      label,
      ...(hint ? { hint } : {}),
      // The option that opens a text field for the member's own words: Chat's box stands in for it.
      ...(TELL.test(label) ? { tell: true } : {}),
    }
  })

  // The question and its context, read from the whole paragraph above option 1 (a question
  // whose paragraph ends in ")" would otherwise be lost, and with it every word).
  const { blocks, tabs } = paragraphAbove(all, raw[first])
  const { question, context } = splitQuestion(blocks)

  const markedAt = found.findIndex((option) => MARKED.test(rows[option.index]))
  // the cursor's option is marked only on a screen that showed pictures, so its picture opens first
  const pictured = !!frame || rows.slice(first, end + 1).some((row) => besidePreview(row) !== row.trim())
  if (pictured && markedAt >= 0) options[markedAt] = { ...options[markedAt], marked: true, ...(frame ? { preview: frame.text } : {}) }
  const submit = multi ? submitOf(options, markedAt, tabs) : null
  return {
    question,
    ...(context ? { context } : {}),
    ...(tabs.length ? { tabs } : {}),
    options,
    ...(submit ? { submit } : {}),
    // a menu whose options carry pictures: the card offers each one, the screen showing the focused option's
    ...(pictured ? { pictured: true, markedNumber: markedAt >= 0 ? options[markedAt].number : 1 } : {}),
  }
}
