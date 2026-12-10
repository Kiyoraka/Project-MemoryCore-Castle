// Whether Codex's input box still holds the words Chat sent, read from its drawn screen (the Log's
// last rows, as TerminalPanel's screenLines gives them).
//
// Codex draws its box as a line that starts with › at the bottom of the screen, its model line under
// it. A message once sent moves up as an echo, also starting with ›, and the box goes back to its
// placeholder ("Ask Codex to do anything"), so only the LAST › line is the box. An approval lists its
// options as › lines too; none of them holds the words, so an approval is never answered by a retry.
// Codex folds a long paste into "[Pasted Content N chars]".
//
// Why it matters: Codex takes an Enter that comes soon after a paste as part of the paste and leaves
// the words in its box. Codex 0.172 needed more than 0.5 s for a short line and more than 0.7 s for a
// long one, so no fixed pause is safe; Chat's landing watch sees the words still there and presses
// Enter once more, or offers "Not sent · Send again".

const HOLD_PREFIX = 40
const SHORTEST_WRAPPED = 10
const squeeze = (text) => String(text ?? '').replace(/\s+/g, '')

/** True when the last › line on `lines` still holds the start of `text`. Pure. */
export function codexBoxHolds(lines, text) {
  const rows = Array.isArray(lines) ? lines : []
  const at = rows.findLastIndex((line) => String(line ?? '').startsWith('›'))
  if (at < 0) return false
  const boxed = squeeze(rows[at].slice(1))
  const said = squeeze(text)
  if (!said || !boxed) return false
  const long = String(text).includes('\n') || [...String(text)].length > 200
  if (long && boxed.startsWith('[PastedContent')) return true
  const head = [...said].slice(0, HOLD_PREFIX).join('')
  // a narrow window wraps the box before the head ends: its first line is then the start of the words
  return boxed.includes(head) || ([...boxed].length >= SHORTEST_WRAPPED && said.startsWith(boxed))
}
