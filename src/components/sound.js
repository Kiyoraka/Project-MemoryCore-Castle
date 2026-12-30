// How loud Castle is, and whether it is silent: one place for every room and window. The top bar's
// speaker and slider change it here; whatever makes a sound asks `loudness`, or follows `watchSound`.
//
// Silence itself is the core's (src-tauri/src/sound.rs): it mutes every window and BROWSER tab at its
// engine, also a sound that never heard of this file. On a Mac the engine has no such switch, so there
// the page quiets its own players (soundquiet.js, which says what that cannot reach).
//
// The volume is kept where WORLD's music has always kept it (world.volume), so a level chosen in an
// older Castle still counts, and players that follow the `castle-music` signal hear it as before.
import { reactive, watch } from 'vue'
import { getSettings, onSound, soundSet } from '../api/castle.js'
import { isMac } from '../platform.js'
import { quietPlayers } from './soundquiet.js'

// a slide or a turn of the wheel is saved once it rests, not on every step
const REST_MS = 300

export const sound = reactive({ silent: false, volume: 0.5 })

const level = (v) => Math.min(1, Math.max(0, Number(v) || 0))

/** How loud a sound plays: its own level at Castle's volume, 0 while Castle is silent. */
export function loudness(own = 1) {
  return sound.silent ? 0 : level(own) * sound.volume
}

/** How loud a voice, a song or a film plays that has always been at its full level: the slider's middle, where
 *  every Castle begins, is that level, and below it all go down together. The silence is the engine's. */
export function voiceLevel(own = 1) {
  return Math.min(1, level(own) * sound.volume * 2)
}

/** Keeps one player at that level while the slider moves. -> stops it. */
export function follow(player, own = () => 1) {
  return watchSound(() => (player.volume = voiceLevel(own())))
}

/** Calls `fn` now and at each change of the silence or the volume. -> stops it. */
export function watchSound(fn) {
  return watch(() => [sound.silent, sound.volume], () => fn(sound), { immediate: true, flush: 'sync' })
}

// Choices of this window the core has not answered yet. Its news of an earlier one never puts the
// speaker or the slider back while a newer one is on its way.
const waiting = { silent: 0, volume: 0 }
let touched = false
let saves = Promise.resolve()

function hear(now) {
  if (!waiting.silent && typeof now?.silent === 'boolean') sound.silent = now.silent
  if (!waiting.volume && typeof now?.volume === 'number') putVolume(level(now.volume))
}

function putVolume(volume) {
  if (volume === sound.volume) return
  sound.volume = volume
  if (typeof window !== 'undefined') window.dispatchEvent(new CustomEvent('castle-music', { detail: { volume } }))
}

// One save at a time, in the order they were chosen. -> '' or, when it failed, the reason in one sentence.
function save(patch) {
  const done = saves.then(async () => {
    try {
      await soundSet(patch)
      return ''
    } catch (error) {
      return typeof error === 'string' && error ? error : 'Castle could not save the sound for the next start.'
    }
  })
  saves = done
  return done
}

/** Silences the whole Castle, or gives it its sound back. -> '' or why the choice was not kept. */
export async function setSilent(on) {
  touched = true
  sound.silent = !!on
  waiting.silent += 1
  const problem = await save({ silent: sound.silent })
  waiting.silent -= 1
  return problem
}

let rest = 0
let resting = null
/** How loud Castle is, 0 to 1. Heard at once, saved when it rests. -> '' or why it was not kept. */
export function setVolume(v) {
  touched = true
  putVolume(level(v))
  clearTimeout(rest)
  if (!resting) {
    waiting.volume += 1
    let settle
    resting = { done: new Promise((resolve) => (settle = resolve)), settle }
  }
  const mine = resting
  rest = setTimeout(async () => {
    resting = null
    const problem = await save({ volume: sound.volume })
    waiting.volume -= 1
    mine.settle(problem)
  }, REST_MS)
  return mine.done
}

async function begin() {
  try {
    await onSound(hear)
    const { settings } = await getSettings()
    // a press while Castle was still answering is newer than what was saved
    if (!touched) hear({ silent: settings?.soundSilent === true, volume: settings?.world?.volume })
  } catch {
    // outside Castle's window: the starting level, and nothing to save
  }
}

if (isMac) {
  const quiet = quietPlayers(window)
  watchSound((now) => quiet(now.silent))
}
begin()
