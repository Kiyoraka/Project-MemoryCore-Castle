// LIBRARY's pure parts: shelves with their counts, search, and what a book's reader says about it.

/** Shelves of `books` (each with `shelf`) as [{ key, label, count }], in order, plus "all" first. */
export function shelvesOf(books = [], labels = {}) {
  const counts = new Map()
  for (const b of books) counts.set(b.shelf, (counts.get(b.shelf) ?? 0) + 1)
  const words = (key) => labels[key] || String(key || 'general').replace(/[-_]/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase())
  return [{ key: '', label: 'All', count: books.length }, ...[...counts].map(([key, count]) => ({ key, label: words(key), count }))]
}

/** The books on `shelf` ('' = all) whose title, subtitle, summary or excerpt holds every word of `query`. */
export function filterBooks(books = [], shelf = '', query = '') {
  const words = String(query).toLowerCase().split(/\s+/).filter(Boolean)
  return books.filter((b) => {
    if (shelf && b.shelf !== shelf) return false
    const hay = [b.title, b.subtitle, b.summary, b.excerpt].filter(Boolean).join(' ').toLowerCase()
    return words.every((w) => hay.includes(w))
  })
}

/** The line above a Spiral book in the reader: '' when it is whole. */
export function previewLine(book, signedIn) {
  if (!book || !book.preview) return ''
  if (book.joinToRead) return 'A preview - sign in with your Library card to read the rest, free.'
  return signedIn ? `A preview (${book.previewWords} of ${book.wordCount} words) - this book is not on your shelf yet.` : `A preview (${book.previewWords} of ${book.wordCount} words) - sign in with your Library card to read the books you own.`
}

/** "$3.00" for a priced card, "Free" otherwise. */
export function priceOf(card) {
  if (!card || card.free || !card.priceCents) return 'Free'
  const amount = (card.priceCents / 100).toFixed(2)
  return (card.currency || 'usd').toLowerCase() === 'usd' ? `$${amount}` : `${amount} ${String(card.currency).toUpperCase()}`
}

/**
 * What the reader offers for a Spiral book, given `kept` (ref -> the edition in My books):
 *  'none'   - nothing to keep (no book, a preview, or an empty one)
 *  'keep'   - Add to My books
 *  'kept'   - In My books, the same edition
 *  'update' - In My books, but the Spiral Library has a newer edition
 */
export function keepState(book, kept = {}) {
  if (!book || book.preview || !String(book.body ?? '').trim()) return 'none'
  if (!Object.prototype.hasOwnProperty.call(kept ?? {}, book.ref)) return 'keep'
  return book.updatedAt && kept[book.ref] !== book.updatedAt ? 'update' : 'kept'
}

/** "1,234 points", "1 point"; '' when the card carries no balance. */
export function pointsText(points) {
  if (typeof points !== 'number' || !Number.isFinite(points)) return ''
  return `${points.toLocaleString('en-US')} ${Math.abs(points) === 1 ? 'point' : 'points'}`
}

const EARNED_WORDS = {
  welcome: 'Welcome gift',
  stars: 'Stars on your repos',
  forks: 'Forks of your repos',
  pulls: 'Merged pull requests',
  purchases: 'Purchases',
  daily: 'Daily visits',
  spent: 'Spent on research',
  received: 'Received for your books',
}

/** Where the balance came from, one line each, as the card lists it: "Stars on your repos: 120". */
export function earnedLines(earned = []) {
  return (earned ?? [])
    .filter((e) => e && e.source && e.points)
    .map((e) => {
      const words = EARNED_WORDS[e.source] || String(e.source).replace(/[-_]/g, ' ').replace(/^\w/, (c) => c.toUpperCase())
      return `${words}: ${e.points.toLocaleString('en-US')}`
    })
}

/**
 * The GitHub part of the Library's card strip:
 *  'hidden' - not signed in, the card not active, or the Portfolio has no GitHub app yet
 *  'link'   - Link GitHub
 *  'linked' - @login with Unlink
 */
export function githubStep(status) {
  if (!status?.signedIn || status.card !== 'active') return 'hidden'
  if (status.github?.linked && status.github.login) return 'linked'
  return status.github?.available ? 'link' : 'hidden'
}

const CURRENCY_WORDS = { myr: 'RM', usd: 'USD', sgd: 'SGD', eur: 'EUR', gbp: 'GBP' }

/** "RM 61.80", "USD 10.00", "-RM 20.60"; '' without a number. */
export function moneyWords(cents, currency = 'myr') {
  if (typeof cents !== 'number' || !Number.isFinite(cents)) return ''
  const mark = CURRENCY_WORDS[String(currency).toLowerCase()] ?? String(currency || '').toUpperCase()
  const amount = (Math.abs(cents) / 100).toLocaleString('en-US', { minimumFractionDigits: 2, maximumFractionDigits: 2 })
  return `${cents < 0 ? '-' : ''}${mark} ${amount}`
}

/** Whether a card has sold anything (his answer: the Earnings button only then). */
export function hasEarnings(e) {
  if (!e) return false
  return (e.rows?.length ?? 0) > 0 || [e.inCents, e.outCents, e.leftCents].some((n) => n) || (e.other ?? []).some((o) => o.inCents || o.outCents || o.leftCents)
}

// LIBRARY's shelves from ChatGPT (chatgpt_import.rs; his pick, Dec 5 2026: design chatgpt-import-1, glass
// shelves of book spines by subject). Their keys are the shelf names slugged: "from-chatgpt-research".
const CHATGPT = 'from-chatgpt'

/** Is this a shelf of chats brought from ChatGPT? Pure. */
export function isChatgptShelf(key) {
  return typeof key === 'string' && (key === CHATGPT || key.startsWith(`${CHATGPT}-`))
}

/** A ChatGPT shelf's name in words: "From ChatGPT - Research", or "From ChatGPT". Pure. */
export function chatgptLabel(key) {
  const rest = String(key ?? '').slice(CHATGPT.length + 1).replace(/[-_]+/g, ' ').trim()
  return rest ? `From ChatGPT - ${rest.replace(/\b\w/g, (c) => c.toUpperCase())}` : 'From ChatGPT'
}

/** The words for every ChatGPT shelf among the books, for shelvesOf's labels. Pure. */
export function chatgptLabels(books = []) {
  const out = {}
  for (const b of books) if (isChatgptShelf(b.shelf)) out[b.shelf] = chatgptLabel(b.shelf)
  return out
}

/** The ChatGPT shelves among `books`, each with its books, in name order: [{ key, label, books }]. Pure. */
export function chatgptShelves(books = []) {
  const by = new Map()
  for (const b of books) {
    if (!isChatgptShelf(b.shelf)) continue
    if (!by.has(b.shelf)) by.set(b.shelf, [])
    by.get(b.shelf).push(b)
  }
  return [...by].sort((a, b) => a[0].localeCompare(b[0])).map(([key, list]) => ({ key, label: chatgptLabel(key), books: list }))
}

const SPINES = ['#1d3a6b', '#1f4d3a', '#6b2a1f', '#5a3a1a', '#16464f', '#3d2a63', '#6b1f3a', '#2f3b52']
/** A spine's colour, the same for the same title every time. Pure. */
export function spineColour(title) {
  let h = 0
  for (const c of String(title ?? '')) h = (h * 31 + c.codePointAt(0)) >>> 0
  return SPINES[h % SPINES.length]
}
