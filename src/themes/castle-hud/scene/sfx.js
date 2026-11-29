// The Cockpit's event sounds, made live with Web Audio (no sound files): the
// acceleration's whoosh, an asteroid's explosion, the danger alarm. They play
// only while Wallpaper sounds is on, HOME is showing and the window is visible, at the same level as the
// music slider's level (the ambience hum is the theme's motionSound, at Castle's 60 % share).

export function createSfx() {
  let ctx = null
  let out = null
  // alerts: the music slider's full level (the ambience hum stays at Castle's 60 % share, themesound.js)
  const levelOf = (v) => (Number.isFinite(Number(v)) ? Math.min(1, Math.max(0, Number(v))) : 0.5)
  let level = levelOf(0.5)
  let hall = null

  function ready() {
    if (!ctx) {
      const Ctx = window.AudioContext || window.webkitAudioContext
      if (!Ctx) return null
      ctx = new Ctx()
      out = ctx.createGain()
      out.gain.value = level
      const limit = ctx.createDynamicsCompressor()
      limit.threshold.value = -6
      limit.ratio.value = 12
      out.connect(limit).connect(ctx.destination)
    }
    if (ctx.state === 'suspended') ctx.resume().catch(() => {})
    return ctx
  }

  const HORN = 0.75 // s, one hangar blast

  function hangar() {
    if (hall) return hall
    const seconds = 2.6
    const len = Math.ceil(ctx.sampleRate * seconds)
    const impulse = ctx.createBuffer(2, len, ctx.sampleRate)
    for (let c = 0; c < 2; c++) {
      const d = impulse.getChannelData(c)
      for (let i = 0; i < len; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / len, 3.2)
    }
    const verb = ctx.createConvolver()
    verb.buffer = impulse
    const wet = ctx.createGain()
    wet.gain.value = 0.55
    verb.connect(wet).connect(out)
    hall = verb
    return hall
  }

  function noise(seconds) {
    const buffer = ctx.createBuffer(1, Math.ceil(ctx.sampleRate * seconds), ctx.sampleRate)
    const d = buffer.getChannelData(0)
    for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1
    const src = ctx.createBufferSource()
    src.buffer = buffer
    return src
  }

  // acceleration: air rushing past, rising then fading over 2.6 s
  function whoosh() {
    if (!ready()) return
    const t = ctx.currentTime
    const src = noise(2.8)
    const band = ctx.createBiquadFilter()
    band.type = 'bandpass'
    band.Q.value = 0.9
    band.frequency.setValueAtTime(260, t)
    band.frequency.exponentialRampToValueAtTime(1800, t + 1.1)
    band.frequency.exponentialRampToValueAtTime(500, t + 2.7)
    const g = ctx.createGain()
    g.gain.setValueAtTime(0.0001, t)
    g.gain.exponentialRampToValueAtTime(0.7, t + 0.9)
    g.gain.exponentialRampToValueAtTime(0.0001, t + 2.7)
    src.connect(band).connect(g).connect(out)
    src.start(t)
  }

  // a gritty edge for the blast (soft clipping)
  function grit(amount) {
    const shaper = ctx.createWaveShaper()
    const n = 1024
    const curve = new Float32Array(n)
    for (let i = 0; i < n; i++) {
      const x = (i / (n - 1)) * 2 - 1
      curve[i] = Math.tanh(x * amount)
    }
    shaper.curve = curve
    return shaper
  }

  // the hit: an explosion - a sharp crack, a gritty roar that darkens, a long low rumble and a sub boom,
  // with crackle in the tail
  function explosion() {
    const t = ctx.currentTime
    const bus = ctx.createGain()
    bus.gain.value = 1
    bus.connect(out)
    // the crack
    const crack = noise(0.12)
    const hp = ctx.createBiquadFilter()
    hp.type = 'highpass'
    hp.frequency.value = 900
    const kg = ctx.createGain()
    kg.gain.setValueAtTime(1.0, t)
    kg.gain.exponentialRampToValueAtTime(0.0001, t + 0.1)
    crack.connect(hp).connect(kg).connect(bus)
    crack.start(t)
    // the roar
    const roar = noise(2.2)
    const lp = ctx.createBiquadFilter()
    lp.type = 'lowpass'
    lp.Q.value = 0.7
    lp.frequency.setValueAtTime(6000, t)
    lp.frequency.exponentialRampToValueAtTime(900, t + 0.35)
    lp.frequency.exponentialRampToValueAtTime(220, t + 1.8)
    const rg = ctx.createGain()
    rg.gain.setValueAtTime(0.0001, t)
    rg.gain.exponentialRampToValueAtTime(1.2, t + 0.02)
    rg.gain.exponentialRampToValueAtTime(0.5, t + 0.5)
    rg.gain.exponentialRampToValueAtTime(0.0001, t + 2.1)
    roar.connect(lp).connect(grit(3)).connect(rg).connect(bus)
    roar.start(t)
    // the rumble: low noise rolling on
    const rumble = noise(2.8)
    const rl = ctx.createBiquadFilter()
    rl.type = 'lowpass'
    rl.frequency.value = 140
    const ug = ctx.createGain()
    ug.gain.setValueAtTime(0.0001, t)
    ug.gain.exponentialRampToValueAtTime(2.2, t + 0.08)
    ug.gain.exponentialRampToValueAtTime(0.0001, t + 2.7)
    rumble.connect(rl).connect(ug).connect(bus)
    rumble.start(t)
    // the sub boom, kept under the roar
    const boom = ctx.createOscillator()
    boom.type = 'sine'
    boom.frequency.setValueAtTime(60, t)
    boom.frequency.exponentialRampToValueAtTime(26, t + 0.9)
    const bg = ctx.createGain()
    bg.gain.setValueAtTime(0.55, t)
    bg.gain.exponentialRampToValueAtTime(0.0001, t + 1.0)
    boom.connect(bg).connect(bus)
    boom.start(t)
    boom.stop(t + 1.05)
    // crackle: sparse sharp sparks through a high band
    const len = Math.ceil(ctx.sampleRate * 1.8)
    const buffer = ctx.createBuffer(1, len, ctx.sampleRate)
    const d = buffer.getChannelData(0)
    for (let i = 0; i < len; i++) if (Math.random() < 0.0022) for (let k = 0; k < 40 && i + k < len; k++) d[i + k] = (Math.random() * 2 - 1) * Math.exp(-k / 8)
    const crackle = ctx.createBufferSource()
    crackle.buffer = buffer
    const ch = ctx.createBiquadFilter()
    ch.type = 'highpass'
    ch.frequency.value = 1500
    const cg = ctx.createGain()
    cg.gain.setValueAtTime(0.0001, t + 0.12)
    cg.gain.exponentialRampToValueAtTime(0.45, t + 0.3)
    cg.gain.exponentialRampToValueAtTime(0.0001, t + 1.9)
    crackle.connect(ch).connect(cg).connect(bus)
    crackle.start(t + 0.12)
  }

  // the danger alarm, one cycle at time `at` (DHelm picks the kind in QA with the keys 1, 2, 3)
  function alarm(at, kind) {
    const g = ctx.createGain()
    const lp = ctx.createBiquadFilter()
    lp.type = 'lowpass'
    lp.frequency.value = 3200
    lp.connect(g).connect(out)
    const tone = (type, freq) => {
      const o = ctx.createOscillator()
      o.type = type
      o.frequency.value = freq
      o.connect(lp)
      return o
    }
    if (kind === 'siren') {
      // a spaceship in danger: a bright, nasal "HAAANNNG" - two buzzy tones a hair apart, shaped by an
      // "aa" vowel (resonances near 900 Hz and 2.4 kHz), fluttering 9 times a second, rising into the
      // note and drooping at the end (the "-ng"), ringing round the hull; 0.75 s
      const shape = ctx.createGain()
      for (const [freq, q, amount] of [[900, 3, 1], [2400, 4, 0.6]]) {
        const band = ctx.createBiquadFilter()
        band.type = 'bandpass'
        band.frequency.value = freq
        band.Q.value = q
        const bg = ctx.createGain()
        bg.gain.value = amount * 2.2
        shape.connect(band).connect(bg).connect(g)
      }
      for (const [type, f] of [['square', 440], ['sawtooth', 443]]) {
        const o = ctx.createOscillator()
        o.type = type
        o.frequency.setValueAtTime(f * 0.9, at)
        o.frequency.exponentialRampToValueAtTime(f, at + 0.06)
        o.frequency.setValueAtTime(f, at + HORN - 0.15)
        o.frequency.exponentialRampToValueAtTime(f * 0.93, at + HORN)
        o.connect(shape)
        o.start(at)
        o.stop(at + HORN + 0.02)
      }
      const flutter = ctx.createOscillator()
      flutter.frequency.value = 9
      const depth = ctx.createGain()
      depth.gain.value = 0.3
      const body = ctx.createGain()
      body.gain.value = 0.7
      flutter.connect(depth).connect(body.gain)
      g.disconnect()
      g.connect(body).connect(out)
      body.connect(hangar())
      flutter.start(at)
      flutter.stop(at + HORN + 0.02)
      g.gain.setValueAtTime(0.0001, at)
      g.gain.exponentialRampToValueAtTime(0.34, at + 0.04)
      g.gain.setValueAtTime(0.34, at + HORN - 0.12)
      g.gain.exponentialRampToValueAtTime(0.0001, at + HORN)
    } else if (kind === 'hangar') {
      // a base's alarm horn: a long, low "BWAAAAH" (two sour tones and an octave under), rising a little
      // at the start, echoing round a metal hangar, 0.75 s
      lp.frequency.value = 1700
      for (const f of [262, 330, 131]) {
        const o = tone('sawtooth', f * 0.86)
        o.frequency.setValueAtTime(f * 0.86, at)
        o.frequency.exponentialRampToValueAtTime(f, at + 0.09)
        o.start(at)
        o.stop(at + HORN + 0.02)
      }
      g.connect(hangar())
      g.gain.setValueAtTime(0.0001, at)
      g.gain.exponentialRampToValueAtTime(0.3, at + 0.05)
      g.gain.setValueAtTime(0.3, at + HORN - 0.08)
      g.gain.exponentialRampToValueAtTime(0.0001, at + HORN)
    } else if (kind === 'warble') {
      // hi-lo two-tone, 0.3 s
      const o = tone('square', 900)
      o.frequency.setValueAtTime(900, at)
      o.frequency.setValueAtTime(650, at + 0.075)
      o.frequency.setValueAtTime(900, at + 0.15)
      o.frequency.setValueAtTime(650, at + 0.225)
      g.gain.setValueAtTime(0.0001, at)
      g.gain.exponentialRampToValueAtTime(0.26, at + 0.01)
      g.gain.setValueAtTime(0.26, at + 0.28)
      g.gain.exponentialRampToValueAtTime(0.0001, at + 0.3)
      o.start(at)
      o.stop(at + 0.31)
    } else if (kind === 'klaxon') {
      // a harsh buzzer: two rough tones a little apart, 0.28 s
      for (const f of [220, 233]) {
        const o = tone('sawtooth', f)
        o.start(at)
        o.stop(at + 0.3)
      }
      g.gain.setValueAtTime(0.0001, at)
      g.gain.exponentialRampToValueAtTime(0.34, at + 0.02)
      g.gain.setValueAtTime(0.34, at + 0.24)
      g.gain.exponentialRampToValueAtTime(0.0001, at + 0.28)
    } else {
      // whoop: a rising siren sweep, 0.3 s (a ship's red alert)
      const o = tone('sawtooth', 380)
      o.frequency.setValueAtTime(380, at)
      o.frequency.exponentialRampToValueAtTime(1100, at + 0.28)
      g.gain.setValueAtTime(0.0001, at)
      g.gain.exponentialRampToValueAtTime(0.3, at + 0.03)
      g.gain.setValueAtTime(0.3, at + 0.25)
      g.gain.exponentialRampToValueAtTime(0.0001, at + 0.3)
      o.start(at)
      o.stop(at + 0.31)
    }
  }

  // the hit: the explosion, and the alarm pulsing as long as the alert blinks (about 2.4 s)
  function impact(kind = 'whoop') {
    if (!ready()) return
    const t = ctx.currentTime
    const step = kind === 'hangar' || kind === 'siren' ? HORN + 0.12 : 0.48
    explosion()
    for (let at = 0.02; at < 2.4; at += step) alarm(t + at, kind)
  }

  // QA: hear one alarm kind on its own
  function preview(kind) {
    if (!ready()) return
    const t = ctx.currentTime
    alarm(t + 0.02, kind)
    alarm(t + 0.02 + (kind === 'hangar' || kind === 'siren' ? HORN + 0.12 : 0.48), kind)
  }

  return {
    whoosh,
    impact,
    preview,
    // the music slider's level (0..1), followed at once
    setVolume(volume) {
      level = levelOf(volume)
      if (out) out.gain.setTargetAtTime(level, ctx.currentTime, 0.05)
    },
    // a context that started suspended (no click yet) begins on the first press
    wake() {
      if (ctx?.state === 'suspended') ctx.resume().catch(() => {})
    },
    close() {
      ctx?.close().catch(() => {})
      ctx = null
    },
  }
}
