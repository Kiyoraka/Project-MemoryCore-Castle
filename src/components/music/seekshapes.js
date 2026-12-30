// The slider's line in a theme's own shape (theme.json "musicSeek"): a constellation with a star, the sea with a low
// sun, a vine with a seed, a flight gauge with a small craft, and a plain line with a knob for a theme that names
// none. Pure: each shape is SVG path text for a line this wide, and SongSlider.vue draws it over the real slider.

export const SEEK_SHAPES = ['line', 'stars', 'sea', 'vine', 'gauge']

/** The shape a theme asks for; a theme that names none, or one Castle does not know, gets the plain line. */
export const seekShape = (theme) => (SEEK_SHAPES.includes(theme?.musicSeek) ? theme.musicSeek : 'line')

/** Free room at both ends, so the mark is never cut off: half the real slider's thumb. */
export const PAD = 9
/** How high the picture is; the line runs through its middle. */
export const HIGH = 20
const MID = HIGH / 2

const clamp = (n, low, high) => Math.min(high, Math.max(low, n))
const r1 = (n) => Math.round(n * 10) / 10
const at = (x, y) => `${r1(x)} ${r1(y)}`

/** How much of a song was played, 0 to 1. */
export const partOf = (time, duration) => (duration > 0 && Number.isFinite(time) ? clamp(time / duration, 0, 1) : 0)
/** Where that part stands on a line this wide. */
export const placeOf = (part, width) => PAD + clamp(part, 0, 1) * Math.max(0, width - PAD * 2)

// The constellation's stars: spread over the line, none quite level or evenly apart, and the same every time.
const LIFT = [2, -3.5, 1.5, -1, 3.5, -2.5, 2.5, -4]
const LEAN = [0, 0.12, -0.14, 0.1, -0.08, 0.15, -0.12]
export function starsOf(width) {
  const inner = Math.max(0, width - PAD * 2)
  const steps = Math.max(2, Math.round(inner / 58))
  return Array.from({ length: steps + 1 }, (_, i) => {
    const lean = i === 0 || i === steps ? 0 : LEAN[i % LEAN.length]
    return { x: PAD + (inner * (i + lean)) / steps, y: MID + LIFT[i % LIFT.length] }
  })
}

/** How high the line is at `x`, so the mark rides on it. */
export function heightAt(shape, x, width) {
  if (shape === 'sea') return MID + 2.6 * Math.sin((x - PAD) / 21)
  if (shape === 'vine') return MID + 2 * Math.sin((x - PAD) / 17)
  if (shape === 'stars') {
    const stars = starsOf(width)
    const next = stars.findIndex((s) => s.x >= x)
    if (next <= 0) return stars[next === 0 ? 0 : stars.length - 1].y
    const [a, b] = [stars[next - 1], stars[next]]
    return a.y + ((b.y - a.y) * (x - a.x)) / (b.x - a.x)
  }
  return MID
}

/** The line itself. */
export function lineOf(shape, width) {
  if (!(width > PAD * 2)) return ''
  if (shape === 'stars') return `M${starsOf(width).map((s) => at(s.x, s.y)).join('L')}`
  const end = width - PAD
  if (shape !== 'sea' && shape !== 'vine') return `M${at(PAD, MID)}L${at(end, MID)}`
  const points = []
  for (let x = PAD; x < end; x += 4) points.push(at(x, heightAt(shape, x, width)))
  points.push(at(end, heightAt(shape, end, width)))
  return `M${points.join('L')}`
}

const star = (x, y, r) => {
  const n = r * 0.24
  return `M${at(x, y - r)}L${at(x + n, y - n)}L${at(x + r, y)}L${at(x + n, y + n)}L${at(x, y + r)}L${at(x - n, y + n)}L${at(x - r, y)}L${at(x - n, y - n)}Z`
}
const round = (r) => `M${-r} 0a${r} ${r} 0 1 0 ${r * 2} 0a${r} ${r} 0 1 0 ${-r * 2} 0Z`

/** What stands along the line: `{ fill, stroke }`, each path text or ''. */
export function trimOf(shape, width) {
  const inner = width - PAD * 2
  if (!(inner > 0)) return { fill: '', stroke: '' }
  if (shape === 'stars') return { fill: starsOf(width).map((s) => star(s.x, s.y, 3)).join(''), stroke: '' }
  if (shape === 'vine') {
    let fill = ''
    for (let i = 0, x = PAD + 20; x < width - PAD - 10; i += 1, x += 34) {
      const y = heightAt('vine', x, width)
      const up = i % 2 ? 1 : -1
      fill += `M${at(x, y)}q1 ${4 * up} 9 ${6 * up}q0 ${-5 * up} -9 ${-6 * up}Z`
    }
    return { fill, stroke: '' }
  }
  if (shape === 'gauge') {
    const steps = Math.max(5, Math.round(inner / 9))
    let stroke = ''
    for (let i = 0; i <= steps; i += 1) {
      const x = PAD + (inner * i) / steps
      const tall = i % 5 ? 2.5 : 5
      stroke += `M${at(x, MID - tall)}L${at(x, MID + tall)}`
    }
    return { fill: '', stroke }
  }
  return { fill: '', stroke: '' }
}

/** The mark where the song is, drawn around 0 0. */
export const MARKS = {
  line: round(4.5),
  stars: star(0, 0, 8.5),
  sea: round(5.5),
  vine: 'M0 -7.5C5 -3 5 3 0 7.5C-5 3 -5 -3 0 -7.5Z',
  gauge: 'M8.5 0L-6 -5.5L-3 0L-6 5.5Z',
}
