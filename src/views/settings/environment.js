// Settings > Data > Environment: the small rules of the page, kept pure for its tests.

/** The variables whose name holds this text, any case; all of them for an empty box. */
export function filterNames(names, query) {
  const wanted = String(query ?? '').trim().toLowerCase()
  return wanted ? names.filter((name) => name.toLowerCase().includes(wanted)) : names
}

/** What splits a list of folders: ; on Windows, : elsewhere. */
export function listSeparator(windows) {
  return windows ? ';' : ':'
}

// a variable that holds a list: Path, PSModulePath, LD_LIBRARY_PATH, XDG_DATA_DIRS, and PATHEXT
// (extensions, split on ; too)
const LISTY = /path$|pathext|_dirs$/i

/** A value as lines to show: a PATH-like one an entry per line (empty entries left out), others whole. */
export function shownLines(name, value, separator) {
  const text = String(value ?? '')
  if (!LISTY.test(name)) return [text]
  return text.split(separator).filter((part) => part.trim() !== '')
}
