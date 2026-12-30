// The MUSIC card's dancing sound: the ring of bars around the cover, and the wave across the card in the manner of the
// theme's slider (bars, a swell of the sea, pods, or the dots of a gauge). Where everything stands is pure; the two
// paint functions only put it on a canvas, in the colours they are given.

export const RING_BARS = 40
/** How many values of the sound the card reads at a time; the ring and the wave are both drawn from them. */
export const BANDS = 32
const STEP = 6 // from one bar of the wave to the next, px

/** How the wave looks beside each shape of the slider. */
export const WAVES = { line: 'bars', stars: 'bars', sea: 'swell', vine: 'pods', gauge: 'dots' }

const clamp01 = (n) => Math.min(1, Math.max(0, n || 0))

/** `n` values that follow the sound: up at once with a beat, and slowly down again, so nothing jitters. */
export function smooth(was, now, n) {
  const out = new Float32Array(n)
  for (let i = 0; i < n; i++) {
    const before = clamp01(was?.[i])
    const next = clamp01(now?.[i])
    out[i] = before + (next - before) * (next > before ? 0.55 : 0.16)
    if (out[i] < 0.004) out[i] = 0
  }
  return out
}

/** Whether every value has come to rest. */
export const atRest = (values) => values.every((v) => v === 0)

/**
 * The sound as the eye should see it. Each band is measured against its own loudest moment of late (`peaks`, which sink
 * again slowly), so the weak high notes dance as far as the low ones; what is barely there stays small.
 * -> { values, peaks }, the peaks for the next time.
 */
export function lively(bands, peaks = null) {
  const top = Float32Array.from(bands, (v, i) => Math.max(clamp01(v), (peaks?.[i] ?? 0) * 0.995, 0.25))
  return { values: Float32Array.from(bands, (v, i) => clamp01((clamp01(v) / top[i]) ** 4)), peaks: top }
}

/** How loud the song is now, 0 to 1, over the bands that sound at all. */
export function loudOf(values) {
  const sounding = values.filter((v) => v > 0.02)
  return sounding.length ? sounding.reduce((sum, v) => sum + v, 0) / sounding.length : 0
}

/** The loudness of the last moments, the newest first: `PAST` of them, about a second and a half. */
export const PAST = 44
export const pastOf = (past, loud) => Float32Array.from({ length: PAST }, (_, i) => (i ? past?.[i - 1] ?? 0 : loud))

/**
 * `n` values over the whole width, the same on both sides. The bands stand in the middle, the low notes first, and each
 * beat runs from there out to both ends (`past`), so all of the wave dances also when a song has no high notes.
 */
export function acrossOf(values, past, n) {
  return Float32Array.from({ length: n }, (_, i) => {
    const out = n > 1 ? Math.abs((i / (n - 1)) * 2 - 1) : 0
    const at = out * (values.length - 1)
    const low = Math.floor(at)
    const next = values[Math.min(values.length - 1, low + 1)]
    const band = values[low] + (next - values[low]) * (at - low)
    // no two bars beside each other are equally high
    const beat = past[Math.round(out * (past.length - 1))] * (0.66 + 0.24 * Math.sin(Math.abs(i - (n - 1) / 2) * 2.4))
    return clamp01(Math.max(band, beat))
  })
}

/** How many bars the wave has across this width. */
export const waveCount = (width) => Math.max(0, Math.floor(width / STEP))

/** The ring, the same on both sides: the low notes at the top, the high ones at the bottom. -> [{ angle, from, to }] */
export function ringOf(values, inner, reach) {
  return Array.from({ length: RING_BARS }, (_, i) => {
    const half = Math.min(i, RING_BARS - i)
    const value = clamp01(values[Math.round((half / (RING_BARS / 2)) * (values.length - 1))])
    return { angle: -Math.PI / 2 + (i / RING_BARS) * Math.PI * 2, from: inner, to: inner + 2 + value * (reach - 2) }
  })
}

/** The wave's bars over the whole width: [{ x, half }], `half` the height above and below the middle. */
export function waveOf(values, width, height) {
  const count = waveCount(width)
  const left = (width - (count - 1) * STEP) / 2
  return Array.from({ length: count }, (_, i) => ({ x: left + i * STEP, half: 1.2 + clamp01(values[i]) * (height / 2 - 1.2) }))
}

/** One line of the sea's swell, a point every few px: `phase` moves it on, the sound lifts it. */
export function swellOf(values, width, height, phase) {
  const points = []
  for (let x = 0; x <= width; x += 5) {
    const value = clamp01(values[Math.min(values.length - 1, Math.floor((x / (width || 1)) * values.length))])
    points.push([x, height / 2 + Math.sin(x / 19 - phase) * (1.2 + value * (height / 2 - 2.4))])
  }
  return points
}

export function paintRing(ctx, values, size, inner, { main, second }) {
  const mid = size / 2
  ctx.lineCap = 'round'
  ctx.lineWidth = 2
  ringOf(values, inner, mid - inner - 1).forEach((bar, i) => {
    const [cos, sin] = [Math.cos(bar.angle), Math.sin(bar.angle)]
    ctx.strokeStyle = i % 2 ? second : main
    ctx.beginPath()
    ctx.moveTo(mid + cos * bar.from, mid + sin * bar.from)
    ctx.lineTo(mid + cos * bar.to, mid + sin * bar.to)
    ctx.stroke()
  })
}

export function paintWave(ctx, look, values, width, height, phase, { main, second }) {
  const mid = height / 2
  ctx.lineCap = 'round'
  if (look === 'swell') {
    // two fainter swells behind the first, each on its own way
    for (const [shift, colour, alpha, wide] of [[2.1, second, 0.45, 1.5], [4.2, second, 0.6, 1.5], [0, main, 1, 2.2]]) {
      ctx.globalAlpha = alpha
      ctx.strokeStyle = colour
      ctx.lineWidth = wide
      ctx.beginPath()
      swellOf(values, width, height, phase + shift).forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)))
      ctx.stroke()
    }
    ctx.globalAlpha = 1
    return
  }
  waveOf(values, width, height).forEach((bar, i) => {
    const colour = i % 2 ? second : main
    ctx.fillStyle = ctx.strokeStyle = colour
    if (look === 'pods') {
      ctx.beginPath()
      ctx.ellipse(bar.x, mid, 1.9, Math.max(1.6, bar.half), 0, 0, Math.PI * 2)
      ctx.fill()
    } else if (look === 'dots') {
      for (let y = 0; y <= bar.half; y += 3.4) {
        ctx.fillRect(bar.x - 1.6, mid - y - 0.9, 3.2, 1.8)
        if (y) ctx.fillRect(bar.x - 1.6, mid + y - 0.9, 3.2, 1.8)
      }
    } else {
      ctx.lineWidth = 2.6
      ctx.beginPath()
      ctx.moveTo(bar.x, mid - bar.half + 1)
      ctx.lineTo(bar.x, mid + bar.half - 1)
      ctx.stroke()
    }
  })
}
