// What a room says after Save: the core gives a new picture or painting a number when another one already
// has the name, so nothing is replaced (memory_rows.rs, doc_name).
const plain = (name) => String(name).replace(/[^\p{L}\p{M}\p{N}_\- ]+/gu, '').replace(/\s+/g, ' ').trim().toLowerCase()

export function savedLine(asked, kept, what) {
  const [now, base] = [plain(kept), plain(String(kept).replace(/ \d+$/, ''))]
  const numbered = base !== now && plain(asked) !== now && plain(asked).startsWith(base)
  return numbered ? `Saved as "${kept}", because another ${what} has that name.` : `Saved as "${kept}".`
}
