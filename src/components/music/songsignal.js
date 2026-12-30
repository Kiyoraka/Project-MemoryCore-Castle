// Whether one of the member's songs plays, so that Castle's other music steps aside and comes back after it.
// Inside a window it is said with the `castle-music` event, as `{ song: true }`, beside the volume and the switch that
// event already carries. A world on another screen and a room in a window of its own are pages of their own, which never
// hear that event, so it is said between Castle's windows too, and a window opened in the middle of a song asks.
import { emit, listen } from '@tauri-apps/api/event'

const SONG = 'castle-song'
const ASK = 'castle-song-ask'

let playing = false
// the window with the player tells and never listens: its own words come back to it late
let teller = false
let hearing = false

/** Whether a song of the member's plays now. */
export const songPlays = () => playing

function tell(on) {
  if (on === playing) return
  playing = on
  if (typeof window !== 'undefined') window.dispatchEvent(new CustomEvent('castle-music', { detail: { song: on } }))
}

/** The player's word: a song began, or it stopped. */
export function saySong(on) {
  if (!teller) {
    teller = true
    listen(ASK, () => emit(SONG, playing).catch(() => {})).catch(() => {})
  }
  if (on === playing) return
  tell(on)
  // outside Castle there is no other window to tell
  emit(SONG, on).catch(() => {})
}

/** For whatever steps aside: `fn(on)` at each change in this window, whichever window the song plays in. -> stop */
export function hearSong(fn) {
  const heard = (event) => typeof event.detail?.song === 'boolean' && fn(event.detail.song)
  window.addEventListener('castle-music', heard)
  if (!hearing) {
    hearing = true
    listen(SONG, (event) => !teller && tell(event.payload === true))
      .then(() => !teller && emit(ASK))
      .catch(() => {})
  }
  return () => window.removeEventListener('castle-music', heard)
}
