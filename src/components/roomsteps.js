// The CHAT rooms' door, as three steps: sign in on the Library, the Library card, the MemoryCore
// Foundation. Signing in happens on the Library page in the member's browser; Castle then connects
// to that sign-in through the Portfolio's desktop page ("Continue as <name>", one click). An active
// Library card opens the Town Square; joining the Foundation opens the Lord's Banquet (E.159).

export const LIBRARY_OPENED_KEY = 'castle.room.libraryOpened'

const FOUNDATION = {
  NONE: "Join the MemoryCore Foundation on your Library card (the MemoryCore tab) to open the Lord's Banquet.",
  PENDING: "Waiting for Kiyo to promote you - the Lord's Banquet opens by itself, nothing to paste.",
  REJECTED: 'This request was not accepted. You can ask again on your Library card.',
  REVOKED: "Your Foundation place was removed, so the Lord's Banquet is closed to you.",
}

/** The first step's line: what the member does next to sign in. */
export function signInLine(member, libraryOpened) {
  if (member?.signedIn) return `Signed in${member.name ? ` as ${member.name}` : ''}.`
  if (member?.expired) return 'Your sign-in ran out - press Connect Castle to sign in again.'
  if (libraryOpened) return 'Signed in on the Library? Press Connect Castle, and your browser asks once to continue as you.'
  return 'Castle opens the Library in your browser; sign in there with Google.'
}

/** The three steps for the member's state ({ signedIn, card, foundation, roomOpen, name, expired }). */
export function roomSteps(member, libraryOpened = false) {
  const signed = !!member?.signedIn
  const card = member?.card === 'active'
  const f = member?.foundation ?? 'NONE'
  const foundationLine = !signed || !card
    ? "After your Library card, join the MemoryCore Foundation on its MemoryCore tab to open the Lord's Banquet."
    : f === 'APPROVED'
      ? member?.roomOpen ? "You are in the Lord's Banquet." : "Promoted - opening the Lord's Banquet…"
      : FOUNDATION[f] ?? 'Castle is checking your Foundation place…'
  return [
    { n: 1, title: 'Sign in with Google', line: signInLine(member, libraryOpened), state: signed ? 'done' : 'todo' },
    {
      n: 2,
      title: 'Your Library card',
      line: !signed
        ? 'Made for you when you sign in. An active card opens the Town Square.'
        : card
          ? member?.roomOpen ? 'Your card is active - the Town Square is open.' : 'Your card is active - opening the Town Square…'
          : member?.card === 'inactive'
            ? 'Your Library card is not active yet - open the Library to set it up.'
            : 'Castle is checking your card…',
      state: card ? 'done' : signed ? 'wait' : 'todo',
    },
    { n: 3, title: 'The MemoryCore Foundation', line: foundationLine, state: f === 'APPROVED' ? 'done' : f === 'PENDING' ? 'wait' : 'todo' },
  ]
}

/** Whether this viewer already opened the Library from Castle (remembered on this computer only). */
export function rememberedLibraryOpened(storage = globalThis.localStorage) {
  try {
    return storage?.getItem(LIBRARY_OPENED_KEY) === '1'
  } catch {
    return false
  }
}

export function rememberLibraryOpened(storage = globalThis.localStorage) {
  try {
    storage?.setItem(LIBRARY_OPENED_KEY, '1')
  } catch {
    // private window or blocked storage: the step simply asks again next time
  }
}
