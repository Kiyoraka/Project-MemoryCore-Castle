// The terminal's last rows, as Chat reads them. Pure, tested.
//
// A program that has just started draws at the top and leaves the rest empty. On a tall screen (a monitor stood
// upright) that empty part alone is longer than what Chat reads, so Chat saw nothing at all: no question to
// answer, and every message refused as "still waking". So the empty rows under the last words are not counted.

/** The last `count` rows of a buffer whose screen runs from `top` to `end` (not included), without the empty ones
 *  below the last words. */
export function lastRows(rowAt, top, end, count) {
  let last = end
  while (last > top && !rowAt(last - 1).trim()) last -= 1
  // nothing drawn yet: only the empty screen is told, never what an earlier session left above it
  const from = last === top ? top : 0
  if (last === top) last = end
  const rows = []
  for (let y = Math.max(from, last - count); y < last; y += 1) rows.push(rowAt(y))
  return rows
}
