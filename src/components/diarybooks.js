// DIARY > Decisions, Lessons and Topics: the companion's three books beside the diary, read-only
// like it. What the room says when a book is empty, which pages belong to a book, how the list
// is filtered by the box, and which page stays open through HOME's minute refresh. Pure, so it
// is tested without a window.

export const BOOKS = ['decision', 'lesson', 'topic']

export const BOOK_EMPTY = {
  decision: 'No decisions yet. Your companion writes down a choice that was not obvious, with its reasons.',
  lesson: 'No lessons yet. When something fails and is fixed, your companion keeps what it learned.',
  topic: 'No topics yet. Ask your companion to save a fix or a command to a topic.',
}

// A page of one of the books lives under db/decision/, db/lesson/ or db/topic/.
export const isBookPage = (file) => /^db\/(decision|lesson|topic)\//.test(file ?? '')

// The shelves whose pages match the box by title (any case) or by date; a shelf left with no
// page is dropped. An empty box gives the shelves back as they are.
export function filterShelves(shelves, query) {
  const q = (query ?? '').trim().toLowerCase()
  if (!q) return shelves
  return shelves
    .map((s) => ({ ...s, pages: s.pages.filter((p) => p.title.toLowerCase().includes(q) || (p.date ?? '').includes(q)) }))
    .filter((s) => s.pages.length)
}

// The page to keep open when the diary's shelves come back from a refresh: a book page stays
// (it is never on the diary shelves), a diary page stays when it is still there, otherwise none.
export function pageToKeep(current, shelves) {
  if (!current) return current
  if (isBookPage(current.file)) return current
  return shelves.flatMap((s) => s.pages).find((p) => p.file === current.file)
}
