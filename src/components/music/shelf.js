// The shelf of the music player: which albums and songs the member has, which take of a song plays, what comes after
// it, and the line being sung. Pure, so all of it is tested without a sound.
import { lineAt, lineTimes, lyricLines } from '../../views/music/lyrics.js'
import { wordLines } from '../../views/music/musicActions.js'

// ---------- the songs ----------

/** The album that holds STUDIO's songs. A star cannot stand in a folder's name, so it is never one of the member's. */
export const LOOSE = '*studio'
export const LOOSE_TITLE = 'Songs from STUDIO'

const partsOf = (path) => String(path ?? '').split(/[\\/]/).filter(Boolean)
const kindRank = (path) => ['mp3', 'm4a', 'ogg', 'wav'].indexOf(String(path).split('.').pop().toLowerCase())

/** "first-rain" -> "First Rain", the same words the core makes of a file's name. */
export const titleOf = (slug) =>
  String(slug ?? '')
    .split(/[-_ ]+/)
    .filter(Boolean)
    .map((w) => w[0].toUpperCase() + w.slice(1))
    .join(' ')

/** "02-first-rain.mp3" -> { take: 2, slug: 'first-rain' }; a name without a number is take 1. */
export function takeOf(name) {
  const stem = String(name ?? '').replace(/\.[^.]+$/, '').toLowerCase()
  const numbered = stem.match(/^(\d{1,3})-(.+)$/)
  return numbered ? { take: Number(numbered[1]), slug: numbered[2] } : { take: 1, slug: stem }
}

/**
 * STUDIO's songs that no album holds, as albums of their own: the loose ones together, and, while MUSIC STUDIO is
 * removed and its albums cannot be read, the songs of each album's folder. Files deeper in an album's folder are its
 * stems and loops, never songs.
 */
export function songAlbums(songs, known = []) {
  const albums = new Map()
  for (const song of songs ?? []) {
    const parts = partsOf(song.path)
    const parent = parts[parts.length - 2] ?? ''
    if (song.group && (known.includes(song.group) || parent !== song.group)) continue
    const folder = song.group || LOOSE
    const { take, slug } = takeOf(song.name)
    if (!albums.has(folder)) albums.set(folder, new Map())
    const tracks = albums.get(folder)
    const key = `${parent}/${slug}`
    if (!tracks.has(key)) tracks.set(key, { slug, title: titleOf(slug), lyrics: '', approved: [], takes: [] })
    const takes = tracks.get(key).takes
    const same = takes.find((t) => t.take === take)
    // the same take kept as an mp3 and as a WAV is one take
    if (!same) takes.push({ take, path: song.path })
    else if (kindRank(song.path) < kindRank(same.path)) same.path = song.path
  }
  return [...albums].map(([folder, tracks]) => ({
    folder,
    title: folder === LOOSE ? LOOSE_TITLE : titleOf(folder),
    cover: null,
    tracks: [...tracks.values()].map((t) => ({ ...t, takes: t.takes.sort((a, b) => a.take - b.take) })),
  }))
}

/** Everything that can be played: MUSIC STUDIO's albums with their sung songs, then STUDIO's own songs. */
export function shelfOf(albums, songs) {
  const read = albums ?? []
  const own = read
    .map((a) => ({ folder: a.folder, title: a.title, cover: a.cover ?? null, tracks: (a.tracks ?? []).filter((t) => t.takes?.length) }))
    .filter((a) => a.tracks.length)
  return [...own, ...songAlbums(songs, read.map((a) => a.folder))]
}

/** The take to play: the newest one the member approved, else the newest. */
export function chooseTake(track) {
  const takes = track?.takes ?? []
  const approved = takes.filter((t) => track.approved?.includes(t.take))
  return approved[approved.length - 1] ?? takes[takes.length - 1] ?? null
}

// ---------- what comes next ----------

export const REPEATS = ['off', 'album', 'song']
export const REPEAT_WORDS = { off: 'Repeat is off', album: 'Repeats the album', song: 'Repeats this song' }

export const nextRepeat = (mode) => REPEATS[(REPEATS.indexOf(mode) + 1) % REPEATS.length]

/** The song after `index` when it ends, or -1 to stop. */
export function songAfter(repeat, index, count) {
  if (!(count > 0)) return -1
  if (repeat === 'song') return index
  if (index < count - 1) return index + 1
  return repeat === 'album' ? 0 : -1
}

/** The song the next button goes to (repeating one song never holds the button), or -1 when there is none. */
export const songNext = (repeat, index, count) => songAfter(repeat === 'album' ? 'album' : 'off', index, count)

/** The song the previous button goes to, or -1 to begin this one again. */
export function songBefore(repeat, index, count, time) {
  if (time > 3) return -1
  if (index > 0) return index - 1
  return repeat === 'album' && count > 1 ? count - 1 : -1
}

// ---------- the sung line ----------

/** The timing file that stands beside a take. */
export const timingFile = (path) => String(path).replace(/\.[^.\\/]+$/, '.timing.json')

/**
 * The line sung at `time`: from the take's own timing when it has one (its words, else the starts of its lines), else
 * MUSIC STUDIO's estimate over the song's length. '' before the first line and for a song without words.
 */
export function lyricAt(lyrics, timing, time, duration) {
  if (!Number.isFinite(time)) return ''
  const sung = wordLines(timing)
  if (sung.length) {
    const line = sung.filter((l) => l.start <= time).pop()
    if (!line) return ''
    return (line.text || line.words.map((w) => w.word.trim()).join(' ')).trim()
  }
  const lines = lyricLines(lyrics)
  const at = lineAt(lineTimes(lines, duration, timing?.lines), time)
  return at >= 0 ? lines[at].text : ''
}

// ---------- the sound as bars ----------

/**
 * The analyser's bins (0..255) as `n` values from 0 to 1. The bands widen as they climb, over the lower two
 * thirds where music lives, so the low notes get as many bars as the high ones.
 */
export function reduceBins(bins, n) {
  const out = new Float32Array(Math.max(0, Math.floor(n) || 0))
  const len = bins?.length ?? 0
  if (!out.length || !len) return out
  const useful = Math.max(1, Math.ceil(len * 0.65))
  let low = 0
  for (let i = 0; i < out.length; i++) {
    const from = Math.min(low, len - 1)
    const to = Math.min(len, Math.max(from + 1, Math.floor(useful * ((i + 1) / out.length) ** 2)))
    let sum = 0
    for (let b = from; b < to; b++) sum += bins[b]
    out[i] = sum / (to - from) / 255
    low = to
  }
  return out
}

// ---------- what was playing ----------

/** The song kept from last time, or null when what was kept cannot be read. */
export function keptSong(text) {
  try {
    const kept = JSON.parse(text)
    if (typeof kept?.folder !== 'string' || typeof kept?.slug !== 'string') return null
    const seconds = (n) => (Number.isFinite(n) && n > 0 ? n : 0)
    return { folder: kept.folder, slug: kept.slug, time: seconds(kept.time), duration: seconds(kept.duration) }
  } catch {
    return null
  }
}
