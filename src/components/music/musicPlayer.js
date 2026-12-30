// ONE music player for the whole Castle: the MUSIC card on HOME plays through it, and the song goes on in every room.
// `player` is the only state anyone reads, and the functions below are the only way a song plays. Nothing here touches
// the browser when it is loaded (the tests load it in node): the audio element and its analyser are made on the first
// play. While a song plays, WORLD's music steps aside (songsignal.js) and comes back after it.
import { reactive } from 'vue'
import { convertFileSrc } from '@tauri-apps/api/core'
import { musicAlbums, studioLibrary } from '../../api/castle.js'
import { parseTiming } from '../../views/music/musicActions.js'
import { sound, voiceLevel, watchSound } from '../sound.js'
import { sharedPlayback } from '../playerstate.js'
import { saySong } from './songsignal.js'
import { chooseTake, keptSong, lyricAt, nextRepeat, reduceBins, REPEATS, shelfOf, songAfter, songBefore, songNext, timingFile } from './shelf.js'

/** Where songs come from. The card's panel shows a switch as soon as there is more than one. */
export const SOURCES = [{ id: 'songs', name: 'MY SONGS' }]

const SONG_KEY = 'castle-music:song'
const REPEAT_KEY = 'castle-music:repeat'
// how often the place in the song is kept while it plays
const KEEP_EVERY_S = 5
// a paused song lets the computer's sound go after this long
const REST_MS = 1500

const UNREAD = 'Your songs could not be read.'
const GONE = 'That song is not on the shelf any more.'
const UNPLAYED = 'This song could not be played.'

function stored(key) {
  try {
    return localStorage.getItem(key)
  } catch {
    return null
  }
}
function keep(key, value) {
  try {
    localStorage.setItem(key, value)
  } catch {
    // remembered until Castle closes only
  }
}

const keptRepeat = stored(REPEAT_KEY)

export const player = reactive({
  source: SOURCES[0].id,
  library: [],
  // the shelf was read once: an empty one now means the member has no songs
  read: false,
  album: null,
  trackIndex: -1,
  take: null,
  cover: '',
  title: '',
  subtitle: '',
  playing: false,
  time: 0,
  duration: 0,
  repeat: REPEATS.includes(keptRepeat) ? keptRepeat : 'off',
  lyric: '',
  error: '',
})

let audio = null
let context = null
let analyser = null
let bins = null
let speakers = null
let resting = 0
let timing = null
let keptAt = 0
let restored = false

const track = () => player.album?.tracks[player.trackIndex] ?? null
const count = () => player.album?.tracks.length ?? 0

/** A file of the member's as an address the page can load, or '' outside Castle. */
export function fileUrl(path) {
  if (!path) return ''
  try {
    return convertFileSrc(path)
  } catch {
    return ''
  }
}

// ---------- the sound ----------

function ensureAudio() {
  if (audio) return audio
  if (typeof Audio === 'undefined') return null
  audio = new Audio()
  // the analyser may only read a song that was asked for this way
  audio.crossOrigin = 'anonymous'
  audio.preload = 'metadata'
  audio.loop = player.repeat === 'song'
  for (const name of ['timeupdate', 'loadedmetadata', 'durationchange']) audio.addEventListener(name, tick)
  audio.addEventListener('play', () => {
    player.playing = true
    player.error = ''
    // STUDIO's and MUSIC STUDIO's players and this one: whichever began last is the one that is heard
    sharedPlayback.claim('music-card', pause)
    saySong(true)
  })
  audio.addEventListener('pause', () => {
    // at a song's end `ended` decides, so WORLD's music does not come back between two songs
    if (!audio.ended) stopped()
  })
  audio.addEventListener('ended', ended)
  audio.addEventListener('error', () => audio.getAttribute('src') && failed())
  watchSound(level)
  if (typeof window !== 'undefined') window.addEventListener('pagehide', keepSong)
  return audio
}

function tick() {
  player.time = audio.currentTime || 0
  if (Number.isFinite(audio.duration) && audio.duration > 0) player.duration = audio.duration
  readLyric()
  if (Math.abs(player.time - keptAt) >= KEEP_EVERY_S) keepSong()
}

function stopped() {
  player.playing = false
  saySong(false)
  keepSong()
  clearTimeout(resting)
  resting = setTimeout(() => !player.playing && context?.suspend?.().catch(() => {}), REST_MS)
}

function failed() {
  player.error = UNPLAYED
  stopped()
}

// The analyser stands before the volume, so the wave dances the same however quiet Castle is. Without Web Audio the
// song still plays, and the bars only rest.
function wake() {
  clearTimeout(resting)
  if (!context) {
    const Ctx = typeof window === 'undefined' ? null : window.AudioContext || window.webkitAudioContext
    if (!Ctx) return
    try {
      context = new Ctx()
      const source = context.createMediaElementSource(audio)
      analyser = context.createAnalyser()
      analyser.fftSize = 512
      speakers = context.createGain()
      source.connect(analyser)
      analyser.connect(speakers)
      speakers.connect(context.destination)
      bins = new Uint8Array(analyser.frequencyBinCount)
      level()
    } catch {
      analyser = null
      speakers = null
    }
  }
  if (context.state === 'suspended') context.resume().catch(() => {})
}

// the top bar's volume and its silence, for the member's songs too
function level() {
  if (!audio) return
  const loud = sound.silent ? 0 : voiceLevel()
  if (speakers) speakers.gain.value = loud
  audio.volume = speakers ? 1 : loud
}

/** The sound now as `n` values from 0 to 1; all 0 while nothing plays. */
export function bars(n) {
  if (!analyser || !player.playing) return new Float32Array(n)
  analyser.getByteFrequencyData(bins)
  return reduceBins(bins, n)
}

function load(at = 0) {
  audio.src = fileUrl(player.take.path)
  if (at > 0) audio.currentTime = at
}

async function start() {
  wake()
  // After its end, or after it could not be read, a file is loaded afresh: going back in it can be refused.
  if (audio.ended || audio.error) audio.load()
  const path = player.take?.path
  try {
    await audio.play()
    return true
  } catch (reason) {
    // another song was chosen while this one was on its way: that one speaks for itself
    if (reason?.name !== 'AbortError' && player.take?.path === path) failed()
    return false
  }
}

function ended() {
  const at = songAfter(player.repeat, player.trackIndex, count())
  if (at < 0) return stopped()
  if (at === player.trackIndex) return start()
  return play(player.album.folder, at)
}

// ---------- the song ----------

function choose(album, index, take) {
  const changed = player.take?.path !== take.path
  const song = album.tracks[index]
  Object.assign(player, { album, trackIndex: index, take, cover: album.cover ?? '', title: song.title, subtitle: album.title, error: '' })
  if (!changed) return
  Object.assign(player, { time: 0, duration: 0, lyric: '' })
  timing = null
  readTiming(take.path)
}

async function readTiming(path) {
  try {
    const answer = await fetch(convertFileSrc(timingFile(path)))
    const read = answer.ok ? parseTiming(await answer.text()) : null
    if (!read || player.take?.path !== path) return
    timing = read
    readLyric()
  } catch {
    // most songs have no timing beside them: the line is then the estimate
  }
}

function readLyric() {
  player.lyric = lyricAt(track()?.lyrics, timing, player.time, player.duration)
}

function keepSong() {
  const song = track()
  if (!song) return
  keptAt = player.time
  keep(SONG_KEY, JSON.stringify({ folder: player.album.folder, slug: song.slug, time: Math.round(player.time), duration: player.duration }))
}

/** Puts back the song of last time, standing still where it was. Its file is opened only when it is played. */
function restore() {
  if (restored) return
  restored = true
  const kept = keptSong(stored(SONG_KEY))
  const album = kept && player.library.find((a) => a.folder === kept.folder)
  const index = album ? album.tracks.findIndex((t) => t.slug === kept.slug) : -1
  if (index < 0 || player.take) return
  choose(album, index, chooseTake(album.tracks[index]))
  player.duration = kept.duration
  player.time = kept.time
  keptAt = kept.time
  readLyric()
}

// ---------- the shelf ----------

let reading = null

/** Reads the shelf, or, once it was read, gives it back unless `again`. The song playing keeps its place in it. */
export function loadLibrary(again = false) {
  if (player.read && !again) return Promise.resolve(player.library)
  reading ??= readLibrary().finally(() => (reading = null))
  return reading
}

async function readLibrary() {
  const [albums, studio] = await Promise.allSettled([musicAlbums(), studioLibrary(true)])
  // While MUSIC STUDIO is removed its albums are refused, and STUDIO's list still knows their songs.
  if (albums.status === 'rejected' && studio.status === 'rejected') {
    player.error = UNREAD
    return player.library
  }
  player.library = shelfOf(albums.value, studio.value?.songs)
  player.read = true
  if (player.error === UNREAD) player.error = ''
  restore()
  followShelf()
  return player.library
}

// a new song in the album of the one playing moves its number: it is found again by its file
function followShelf() {
  if (!player.take) return
  const album = player.library.find((a) => a.folder === player.album.folder)
  const index = album ? album.tracks.findIndex((t) => t.takes.some((k) => k.path === player.take.path)) : -1
  if (index < 0) return
  Object.assign(player, { album, trackIndex: index, cover: album.cover ?? '', title: album.tracks[index].title, subtitle: album.title })
}

// ---------- the buttons ----------

/** Plays the song at `index` of an album. */
export async function play(folder, index = 0) {
  const album = player.library.find((a) => a.folder === folder)
  const take = chooseTake(album?.tracks[index])
  if (!take) {
    player.error = GONE
    if (!audio || audio.paused) stopped()
    return false
  }
  const same = player.take?.path === take.path
  choose(album, index, take)
  if (!ensureAudio()) return false
  if (!same || !audio.getAttribute('src')) load(player.time)
  return start()
}

/** Play or pause. With no song chosen yet, the first one on the shelf. */
export async function toggle() {
  if (!player.take) {
    const [first] = await loadLibrary()
    return first ? play(first.folder, 0) : false
  }
  if (player.playing) return pause()
  return play(player.album.folder, player.trackIndex)
}

export function pause() {
  audio?.pause()
}

/** Whether the next button leads anywhere. */
export const hasNext = () => songNext(player.repeat, player.trackIndex, count()) >= 0

export function next() {
  const at = songNext(player.repeat, player.trackIndex, count())
  if (at >= 0) return play(player.album.folder, at)
}

export function prev() {
  if (!player.take) return
  const at = songBefore(player.repeat, player.trackIndex, count(), player.time)
  return at >= 0 ? play(player.album.folder, at) : seek(0)
}

/** Goes to a second of the song; before its file is open, that is where it will begin. */
export function seek(seconds) {
  if (!player.take || !Number.isFinite(seconds)) return
  const at = Math.max(0, player.duration > 0 ? Math.min(player.duration, seconds) : seconds)
  player.time = at
  if (audio?.getAttribute('src')) audio.currentTime = at
  readLyric()
  keepSong()
}

export function cycleRepeat() {
  player.repeat = nextRepeat(player.repeat)
  keep(REPEAT_KEY, player.repeat)
  // one song repeats inside the audio element itself, without a gap
  if (audio) audio.loop = player.repeat === 'song'
}
