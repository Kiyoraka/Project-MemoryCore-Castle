import { describe, expect, it } from 'vitest'
import { LOOSE, chooseTake, keptSong, lyricAt, nextRepeat, reduceBins, shelfOf, songAfter, songBefore, songNext, takeOf, timingFile, titleOf } from './shelf.js'

const song = (path, group = null) => ({ path, name: path.split(/[\\/]/).pop(), group, at: 1 })
const album = (folder, tracks) => ({ folder, title: titleOf(folder), cover: null, tracks })
const sung = (slug, takes = [1], approved = []) => ({ slug, title: titleOf(slug), lyrics: '', approved, takes: takes.map((take) => ({ take, path: `D:\\memory\\music\\a\\0${take}-${slug}.mp3` })) })

describe('the shelf', () => {
  it("shows MUSIC STUDIO's albums with the songs that were sung, and no empty album", () => {
    const shelf = shelfOf([album('a', [sung('rain'), { slug: 'later', title: 'Later', takes: [] }]), album('b', [{ slug: 'idea', title: 'Idea', takes: [] }])], [])
    expect(shelf.map((a) => a.folder)).toEqual(['a'])
    expect(shelf[0].tracks.map((t) => t.slug)).toEqual(['rain'])
  })

  it("puts STUDIO's loose songs in an album of their own, and never an album's songs twice", () => {
    const shelf = shelfOf([album('a', [sung('rain')])], [
      song('D:\\memory\\music\\a\\01-rain.mp3', 'a'),
      song('D:\\memory\\music\\lone-star.mp3'),
      song('/home/lyra/memory/media-generation/music/night-walk.wav'),
    ])
    expect(shelf.map((a) => a.title)).toEqual(['A', 'Songs from STUDIO'])
    expect(shelf[1].folder).toBe(LOOSE)
    expect(shelf[1].tracks.map((t) => t.title)).toEqual(['Lone Star', 'Night Walk'])
  })

  it('still finds the albums by their folders while MUSIC STUDIO is removed, without their stems', () => {
    const shelf = shelfOf(undefined, [
      song('D:\\memory\\music\\first-songs\\01-rain.wav', 'first-songs'),
      song('D:\\memory\\music\\first-songs\\01-rain.mp3', 'first-songs'),
      song('D:\\memory\\music\\first-songs\\02-rain.mp3', 'first-songs'),
      song('D:\\memory\\music\\first-songs\\stems\\01-drums.mp3', 'first-songs'),
    ])
    expect(shelf).toHaveLength(1)
    expect(shelf[0].title).toBe('First Songs')
    expect(shelf[0].tracks).toHaveLength(1)
    // the WAV and the mp3 of a take are one take, and the mp3 is played
    expect(shelf[0].tracks[0].takes).toEqual([
      { take: 1, path: 'D:\\memory\\music\\first-songs\\01-rain.mp3' },
      { take: 2, path: 'D:\\memory\\music\\first-songs\\02-rain.mp3' },
    ])
  })

  it('is empty for a member with no songs', () => {
    expect(shelfOf([], [])).toEqual([])
    expect(shelfOf(undefined, undefined)).toEqual([])
  })

  it('reads a take from a name as the core does', () => {
    expect(takeOf('02-first-rain.mp3')).toEqual({ take: 2, slug: 'first-rain' })
    expect(takeOf('First-Rain.mp3')).toEqual({ take: 1, slug: 'first-rain' })
    expect(takeOf('2026-rain.mp3')).toEqual({ take: 1, slug: '2026-rain' })
  })

  it('plays the newest approved take, else the newest', () => {
    expect(chooseTake(sung('rain', [1, 2, 3], [1, 2])).take).toBe(2)
    expect(chooseTake(sung('rain', [1, 2, 3])).take).toBe(3)
    expect(chooseTake(sung('rain', []))).toBeNull()
    expect(chooseTake(undefined)).toBeNull()
  })
})

describe('what comes next', () => {
  it('goes on through the album and stops, begins it again, or sings one song again', () => {
    expect(songAfter('off', 0, 3)).toBe(1)
    expect(songAfter('off', 2, 3)).toBe(-1)
    expect(songAfter('album', 2, 3)).toBe(0)
    expect(songAfter('song', 1, 3)).toBe(1)
    expect(songAfter('album', 0, 0)).toBe(-1)
  })

  it('lets the next button leave a song that repeats', () => {
    expect(songNext('song', 0, 3)).toBe(1)
    expect(songNext('song', 2, 3)).toBe(-1)
    expect(songNext('album', 2, 3)).toBe(0)
  })

  it('goes back to the start of a song first, then to the one before', () => {
    expect(songBefore('off', 1, 3, 10)).toBe(-1)
    expect(songBefore('off', 1, 3, 2)).toBe(0)
    expect(songBefore('off', 0, 3, 0)).toBe(-1)
    expect(songBefore('album', 0, 3, 0)).toBe(2)
  })

  it('turns repeat round its three ways', () => {
    expect(['off', 'album', 'song'].map(nextRepeat)).toEqual(['album', 'song', 'off'])
  })
})

describe('the sung line', () => {
  const lyrics = '[Verse 1]\npaper lanterns rise\nand the river keeps the light'

  it("follows the take's own words", () => {
    const timing = { lines: [2, 6], texts: ['paper lanterns rise', null], words: [{ word: 'paper', start: 2, end: 3 }, { word: ' river ', start: 6, end: 7 }, { word: 'light', start: 7, end: 8 }] }
    expect(lyricAt(lyrics, timing, 1, 60)).toBe('')
    expect(lyricAt(lyrics, timing, 3, 60)).toBe('paper lanterns rise')
    expect(lyricAt(lyrics, timing, 7, 60)).toBe('river light')
  })

  it('follows the starts of the lines when there are no words', () => {
    const timing = { lines: [2, 30], texts: [null, null], words: [] }
    expect(lyricAt(lyrics, timing, 29, 60)).toBe('paper lanterns rise')
    expect(lyricAt(lyrics, timing, 30, 60)).toBe('and the river keeps the light')
  })

  it('guesses without a timing, and is quiet for a song without words', () => {
    expect(lyricAt(lyrics, null, 1, 60)).toBe('')
    expect(lyricAt(lyrics, null, 59, 60)).toBe('and the river keeps the light')
    expect(lyricAt('[Instrumental]', null, 30, 60)).toBe('')
    expect(lyricAt(undefined, null, 30, 60)).toBe('')
    expect(lyricAt(lyrics, null, 30, 0)).toBe('')
  })

  it('finds the timing file beside the take', () => {
    expect(timingFile('D:\\my.songs\\01-rain.mp3')).toBe('D:\\my.songs\\01-rain.timing.json')
  })
})

describe('the sound as bars', () => {
  it('gives as many values as asked for, each from 0 to 1', () => {
    const out = reduceBins(new Uint8Array(256).fill(255), 32)
    expect(out).toHaveLength(32)
    expect([...out].every((v) => v === 1)).toBe(true)
    expect([...reduceBins([], 4)]).toEqual([0, 0, 0, 0])
  })

  it('keeps the low notes at the start', () => {
    const bins = new Uint8Array(256)
    bins.fill(200, 0, 4)
    const out = reduceBins(bins, 32)
    expect(out[0]).toBeGreaterThan(0.7)
    expect(out[31]).toBe(0)
  })
})

describe('the song kept from last time', () => {
  it('is read back, and anything broken is nothing', () => {
    expect(keptSong('{"folder":"a","slug":"rain","time":41,"duration":200}')).toEqual({ folder: 'a', slug: 'rain', time: 41, duration: 200 })
    expect(keptSong('{"folder":"a","slug":"rain","time":"x"}')).toEqual({ folder: 'a', slug: 'rain', time: 0, duration: 0 })
    for (const broken of [null, '', '{', '[]', 'null', '{"folder":1}']) expect(keptSong(broken)).toBeNull()
  })
})
