// Who the member is, said in the top bar (his words, Dec 4 2026; the Portfolio's `userType`, E.154 -
// never called a rank, which is the Library's points ladder): TRAVELLER (not signed in), CIVILIAN
// (a Library card), LORD (a MemoryCore Foundation member) or RULER. A ruler may name
// their own Castle instead (Settings > About > Your Castle's name). A client edition's own word
// always comes first (edition.js). Read from the Portfolio's answer (memberStatus) at start, on
// every sign-in or sign-out, and every half hour; the last word is kept for when it can't be read.
import { ref } from 'vue'
import { getSettings, memberStatus } from '../api/castle.js'
import { titleSuffix } from './edition.js'

export const USER_TYPES = Object.freeze(['TRAVELLER', 'CIVILIAN', 'LORD', 'RULER'])
const KEPT = 'castle.userType'
const EVERY_MS = 30 * 60 * 1000

/** Who a member status says this is: the Portfolio's userType when it sends one, else worked out the same way. Pure. */
export function userTypeOf(status) {
  if (!status?.signedIn || status.expired || status.card !== 'active') return 'TRAVELLER'
  const said = String(status.userType ?? '').toUpperCase()
  if (USER_TYPES.includes(said) && said !== 'TRAVELLER') return said
  if (status.ruler?.is) return 'RULER'
  if (status.foundation === 'APPROVED') return 'LORD'
  return 'CIVILIAN'
}

/** Whether a status could be read at all (a read that never reached the Portfolio keeps the last type). Pure. */
export function readable(status) {
  return !!status && !(status.signedIn && status.problem && status.card !== 'active' && !status.expired)
}

/** A ruler's own name as the top bar says it: letters, digits and spaces, at most 20. Pure. */
export function cleanName(name) {
  const words = String(name ?? '').replace(/[^\p{L}\p{N} ]/gu, '').replace(/\s+/g, ' ').trim()
  return words.slice(0, 20).trim().toUpperCase()
}

/** The word after MEMORYCORE: the edition's, else the ruler's own name, else the type. Pure. */
export function titleWord({ edition, userType, castleName }) {
  const editionWord = titleSuffix(edition)
  if (editionWord) return editionWord
  if (userType === 'RULER' && cleanName(castleName)) return cleanName(castleName)
  return USER_TYPES.includes(userType) ? userType : 'TRAVELLER'
}

function kept() {
  try { return globalThis.localStorage?.getItem(KEPT) || 'TRAVELLER' } catch { return 'TRAVELLER' }
}

export const userType = ref(kept())
export const castleName = ref('')

/** A name just saved in Settings shows at once. */
export function setCastleName(name) {
  castleName.value = name ?? ''
}

async function read() {
  try { castleName.value = (await getSettings())?.settings?.castleName ?? '' } catch {}
  try {
    const status = await memberStatus()
    if (!readable(status)) return
    userType.value = userTypeOf(status)
    try { globalThis.localStorage?.setItem(KEPT, userType.value) } catch {}
  } catch {}
}

let started = false
/** Starts the reading once (the top bar calls it). */
export function watchUserType() {
  if (started) return
  started = true
  read()
  globalThis.window?.addEventListener?.('castle-member-changed', read)
  setInterval(read, EVERY_MS)
}
