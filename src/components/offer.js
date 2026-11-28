// The offer sheet's pure parts (MY TECH, Stage 4): what a ruler fills in to offer one of their own
// technologies. His rules: US dollars; his share is on top of the seller's price; a ruler chooses
// money, points or either for each item; everything starts private and goes to his review first.

export const PAID_BY = [
  { value: 'money', label: 'Money' },
  { value: 'points', label: 'Points' },
  { value: 'either', label: 'Either' },
]
export const AUDIENCE = [
  { value: 'everyone', label: 'Everyone' },
  { value: 'rulers', label: 'Rulers only' },
]

/** A fresh offer for one of the member's items. */
export function emptyOffer(item) {
  return { kind: item?.kind ?? '', id: item?.id ?? '', title: item?.title ?? '', priceUsd: '', paidBy: 'money', audience: 'everyone', words: '', pictures: [], needs: [] }
}

/** The price in cents from what was typed ("2", "2.50"); null when it is not a price. */
export function priceCents(typed) {
  const t = String(typed ?? '').trim()
  if (!/^\d{1,4}(\.\d{1,2})?$/.test(t)) return null
  return Math.round(parseFloat(t) * 100)
}

/** What the buyer pays: the seller's price plus his share of 10 percent on top (his rule). */
export function buyerPays(cents) {
  return Number.isFinite(cents) ? Math.round(cents * 1.1) : null
}

/** What stops the offer from going to review, in plain words; '' when it may go. */
export function offerProblem(o) {
  if (!o?.kind || !o?.id) return 'Choose one of your own technologies first.'
  if (o.paidBy !== 'points') {
    const c = priceCents(o.priceUsd)
    if (c === null || c < 100) return 'Set a price of at least 1 US dollar.'
  }
  if (!String(o.words ?? '').trim()) return 'Say in a few words what it does.'
  if (String(o.words).length > 400) return 'Keep the words under 400 letters.'
  if ((o.pictures ?? []).length < 1 || o.pictures.length > 3) return 'Add one to three pictures of it.'
  return ''
}
