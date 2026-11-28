// SPACE TECH's sky (Knowledge as Currency, Stage 5's scene): Deep Space (recipe by Ashran Helmi ·
// ashranhelmi.com, reused as it is) with a swirling galaxy layer, a camera that flies between the
// levels, clicking on objects and labels placed over the canvas - both new to Castle's 3D. Its own
// small renderer, capped at 30 frames a second and resting while the Library is not shown.
//
//   universe -> one swirl per galaxy (a country)        the levels are built by level builders
//   galaxy   -> its rulers as stars (scene/galaxy.js)   below, each returning { pickables, labels,
//   star     -> planets, belts and moons (later)        focus, update, dispose }
import * as THREE from 'three'
import { createSpaceBackdrop, seeded } from '../world3d/space.js'
import { QUALITIES, rulersIn } from './universe.js'

const CLICK_PX = 6 // a drag longer than this is a turn of the view, not a click

// the galaxies' colours: core, arm, dust (one per galaxy, by its place in the list)
export const GALAXY_TONES = [
  ['#ffe2a8', '#6f8dff', '#c46bff'],
  ['#ffd1a1', '#ff8a5c', '#7b5cff'],
  ['#ffe9f2', '#ff7ac8', '#5ab8ff'],
  ['#fff0c2', '#8f7bff', '#ff6fa8'],
  ['#e8fff4', '#5fe0c2', '#5a7bff'],
]

/** Where each galaxy sits in the universe: the first in the middle, the rest on a wide ring. Pure. */
export function galaxyPlaces(count, seed = 3) {
  const rand = seeded(seed)
  const places = []
  for (let i = 0; i < count; i++) {
    if (i === 0) {
      places.push({ x: 0, y: 0, z: 0, tilt: 0.35 })
      continue
    }
    const angle = ((i - 1) / Math.max(1, count - 1)) * Math.PI * 2 + 0.6
    const radius = 70 + rand() * 18
    places.push({ x: Math.cos(angle) * radius, y: (rand() - 0.5) * 22, z: Math.sin(angle) * radius * 0.7, tilt: 0.2 + rand() * 0.6 })
  }
  return places
}

/** A galaxy's size by how many rulers it holds (so a busy country is a bigger swirl). Pure. */
export function galaxyRadius(rulerCount) {
  return 12 + Math.min(14, Math.sqrt(Math.max(0, rulerCount)) * 5)
}

let glowTexture = null
/** A soft round glow, drawn once and shared by every sprite. */
export function glow() {
  if (glowTexture) return glowTexture
  const size = 128
  const c = document.createElement('canvas')
  c.width = c.height = size
  const g = c.getContext('2d')
  const grad = g.createRadialGradient(size / 2, size / 2, 0, size / 2, size / 2, size / 2)
  grad.addColorStop(0, 'rgba(255,255,255,1)')
  grad.addColorStop(0.18, 'rgba(255,255,255,0.75)')
  grad.addColorStop(0.45, 'rgba(255,255,255,0.18)')
  grad.addColorStop(1, 'rgba(255,255,255,0)')
  g.fillStyle = grad
  g.fillRect(0, 0, size, size)
  glowTexture = new THREE.CanvasTexture(c)
  glowTexture.colorSpace = THREE.SRGBColorSpace
  return glowTexture
}

export function glowSprite(colour, scale, opacity = 1) {
  const sprite = new THREE.Sprite(new THREE.SpriteMaterial({ map: glow(), color: new THREE.Color(colour), transparent: true, opacity, depthWrite: false, blending: THREE.AdditiveBlending }))
  sprite.scale.setScalar(scale)
  return sprite
}

const SWIRL_VERTEX = `
  attribute float radius;
  attribute float angle;
  attribute float lift;
  attribute vec3 tone;
  attribute float size;
  uniform float time;
  uniform float scale;
  varying vec3 vTone;
  void main() {
    // inner stars turn faster than outer ones, so the arms wind slowly
    float a = angle + time * 0.35 / sqrt(max(radius, 0.6));
    vec3 p = vec3(cos(a) * radius, lift, sin(a) * radius);
    vec4 mv = modelViewMatrix * vec4(p, 1.0);
    // up close a galaxy's stars stay fine points, never blots over what is in front of them
    gl_PointSize = min(size * scale / max(-mv.z, 0.1), 3.5);
    gl_Position = projectionMatrix * mv;
    vTone = tone;
  }
`
const SWIRL_FRAGMENT = `
  varying vec3 vTone;
  uniform float dim;
  uniform float alpha;
  uniform float softness;
  void main() {
    float d = length(gl_PointCoord - 0.5) * 2.0;
    if (d > 1.0) discard;
    // a star is a bright point with a little halo; dust is one soft breath of light
    float a = mix(exp(-d * d * 9.0) + 0.25 * (1.0 - d), pow(1.0 - d, 2.2), softness) * alpha * dim;
    gl_FragColor = vec4(vTone * a, a);
  }
`

/** A normal random number (mean 0, spread 1) from two uniform ones. */
function gauss(rand) {
  return Math.sqrt(-2 * Math.log(Math.max(1e-6, rand()))) * Math.cos(2 * Math.PI * rand())
}

let discTexture = null
/** The milky disc under the arms: warm in the middle, fading to nothing at the rim. Drawn once. */
function disc() {
  if (discTexture) return discTexture
  const size = 256
  const c = document.createElement('canvas')
  c.width = c.height = size
  const g = c.getContext('2d')
  const grad = g.createRadialGradient(size / 2, size / 2, 0, size / 2, size / 2, size / 2)
  grad.addColorStop(0, 'rgba(255,240,215,0.95)')
  grad.addColorStop(0.12, 'rgba(255,214,170,0.55)')
  grad.addColorStop(0.35, 'rgba(170,150,255,0.18)')
  grad.addColorStop(0.7, 'rgba(90,110,255,0.06)')
  grad.addColorStop(1, 'rgba(0,0,0,0)')
  g.fillStyle = grad
  g.fillRect(0, 0, size, size)
  discTexture = new THREE.CanvasTexture(c)
  discTexture.colorSpace = THREE.SRGBColorSpace
  return discTexture
}

/** Points that turn with the galaxy: inner ones faster than outer ones, so the arms wind slowly. */
function swirlPoints(list, uniforms) {
  const n = list.length
  const radii = new Float32Array(n)
  const angles = new Float32Array(n)
  const lifts = new Float32Array(n)
  const colours = new Float32Array(n * 3)
  const sizes = new Float32Array(n)
  list.forEach((s, i) => {
    radii[i] = s.r
    angles[i] = s.a
    lifts[i] = s.y
    colours.set([s.c.r, s.c.g, s.c.b], i * 3)
    sizes[i] = s.size
  })
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.BufferAttribute(new Float32Array(n * 3), 3))
  geometry.setAttribute('radius', new THREE.BufferAttribute(radii, 1))
  geometry.setAttribute('angle', new THREE.BufferAttribute(angles, 1))
  geometry.setAttribute('lift', new THREE.BufferAttribute(lifts, 1))
  geometry.setAttribute('tone', new THREE.BufferAttribute(colours, 3))
  geometry.setAttribute('size', new THREE.BufferAttribute(sizes, 1))
  geometry.boundingSphere = new THREE.Sphere(new THREE.Vector3(), Math.max(...list.map((s) => s.r), 1) + 2)
  const material = new THREE.ShaderMaterial({ uniforms, vertexShader: SWIRL_VERTEX, fragmentShader: SWIRL_FRAGMENT, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending })
  return new THREE.Points(geometry, material)
}

/**
 * One galaxy: a dense glowing bulge, four arms (two strong, two faint) wound on a logarithmic
 * spiral, a field of stars between them, soft dust clouds along the inner edge of each arm, and a
 * milky disc underneath. `count` is the stars; the dust is a fifth of that.
 */
export function createSwirl({ radius, tones, count, seed }) {
  const rand = seeded(seed)
  const [core, arm, dust] = tones.map((t) => new THREE.Color(t))
  const white = new THREE.Color('#f4f7ff')
  const R = radius
  const WIND = 3.1 // how tightly the arms wind
  const armAngle = (k, r) => k * (Math.PI / 2) + Math.log(1 + (r / R) * 6) * WIND
  const stars = []
  const clouds = []
  for (let i = 0; i < count; i++) {
    const roll = rand()
    const c = new THREE.Color()
    if (roll < 0.16) {
      // the bulge: a bright, round crowd in the middle
      const r = Math.abs(gauss(rand)) * R * 0.13
      c.copy(white).lerp(core, 0.4 + rand() * 0.6)
      stars.push({ r, a: rand() * Math.PI * 2, y: gauss(rand) * R * 0.06 * (1 - r / (R * 0.4)), c, size: 1.4 + rand() * 1.6 })
    } else if (roll < 0.8) {
      // the arms: most stars, thicker near the middle, the two strong arms fuller
      const k = rand() < 0.68 ? (rand() < 0.5 ? 0 : 2) : rand() < 0.5 ? 1 : 3
      const t = Math.pow(rand(), 0.8)
      const r = R * (0.1 + t * 0.92)
      const spread = gauss(rand) * (0.16 + t * 0.22) * (k % 2 ? 1.3 : 1)
      c.copy(arm).lerp(dust, Math.min(1, t * 1.1 + gauss(rand) * 0.15))
      if (rand() < 0.08) c.lerp(white, 0.7) // a young bright star
      const big = rand() < 0.025
      stars.push({ r, a: armAngle(k, r) + spread, y: gauss(rand) * R * 0.025, c, size: big ? 2.6 + rand() * 1.4 : 0.7 + rand() * 1.1 })
    } else {
      // the field between the arms: fainter and evenly spread
      const r = R * Math.sqrt(rand()) * 1.02
      c.copy(arm).lerp(dust, rand()).multiplyScalar(0.55)
      stars.push({ r, a: rand() * Math.PI * 2, y: gauss(rand) * R * 0.03, c, size: 0.6 + rand() * 0.8 })
    }
  }
  const dustCount = Math.round(count / 5)
  for (let i = 0; i < dustCount; i++) {
    const k = Math.floor(rand() * 4)
    const t = Math.pow(rand(), 0.9)
    const r = R * (0.12 + t * 0.85)
    const c = new THREE.Color().copy(dust).lerp(arm, rand() * 0.6)
    if (rand() < 0.3) c.lerp(core, 0.35)
    // just inside the arm, where real galaxies keep their dust lanes
    clouds.push({ r, a: armAngle(k, r) - 0.12 + gauss(rand) * 0.2, y: gauss(rand) * R * 0.02, c, size: 7 + rand() * 12 })
  }
  const uniforms = { time: { value: 0 }, scale: { value: 180 }, dim: { value: 1 }, alpha: { value: 1 }, softness: { value: 0 } }
  const dustUniforms = { time: uniforms.time, scale: uniforms.scale, dim: uniforms.dim, alpha: { value: 0.09 }, softness: { value: 1 } }
  const group = new THREE.Group()
  const sheet = new THREE.Mesh(
    new THREE.PlaneGeometry(R * 2.3, R * 2.3),
    new THREE.MeshBasicMaterial({ map: disc(), transparent: true, opacity: 0.55, depthWrite: false, blending: THREE.AdditiveBlending, side: THREE.DoubleSide }),
  )
  sheet.rotation.x = -Math.PI / 2
  group.add(sheet)
  group.add(swirlPoints(clouds, dustUniforms))
  group.add(swirlPoints(stars, uniforms))
  return { points: group, uniforms }
}

const DOT_VERTEX = `
  attribute vec3 tone;
  attribute float size;
  attribute float fade;
  uniform float scale;
  varying vec3 vTone;
  varying float vFade;
  void main() {
    vec4 mv = modelViewMatrix * vec4(position, 1.0);
    gl_PointSize = size * scale / max(-mv.z, 0.1);
    gl_Position = projectionMatrix * mv;
    vTone = tone;
    vFade = fade;
  }
`
const DOT_FRAGMENT = `
  varying vec3 vTone;
  varying float vFade;
  uniform float dim;
  void main() {
    float d = length(gl_PointCoord - 0.5) * 2.0;
    if (d > 1.0) discard;
    float a = (exp(-d * d * 7.0) + 0.2 * (1.0 - d)) * vFade * dim;
    gl_FragColor = vec4(vTone * a, a);
  }
`

function dotMaterial() {
  return new THREE.ShaderMaterial({ uniforms: { scale: { value: 180 }, dim: { value: 1 } }, vertexShader: DOT_VERTEX, fragmentShader: DOT_FRAGMENT, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending })
}

/**
 * A body made of light: `count` points crowded toward the middle of a ball of `radius`, white-hot at
 * the heart and `colour` toward the edge. Stars and planets are both drawn this way (his word,
 * Nov 28: "it also a particles"). Turn it with its `rotation` for a living shimmer.
 */
export function particleBall({ count, radius, colour, heart = '#ffffff', seed = 1, size = 1 }) {
  const rand = seeded(seed)
  const edge = new THREE.Color(colour)
  const hot = new THREE.Color(heart)
  const positions = new Float32Array(count * 3)
  const tones = new Float32Array(count * 3)
  const sizes = new Float32Array(count)
  const fades = new Float32Array(count)
  const c = new THREE.Color()
  for (let i = 0; i < count; i++) {
    // a direction on the sphere, and a distance that crowds the points toward the middle
    const u = rand() * 2 - 1
    const a = rand() * Math.PI * 2
    const s = Math.sqrt(1 - u * u)
    const r = radius * Math.pow(rand(), 1.8)
    positions.set([Math.cos(a) * s * r, u * r, Math.sin(a) * s * r], i * 3)
    const out = r / radius
    c.copy(hot).lerp(edge, Math.min(1, out * 1.4))
    tones.set([c.r, c.g, c.b], i * 3)
    sizes[i] = size * (0.5 + rand() * 0.9) * (1.3 - out * 0.6)
    fades[i] = 0.55 + (1 - out) * 0.45
  }
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3))
  geometry.setAttribute('tone', new THREE.BufferAttribute(tones, 3))
  geometry.setAttribute('size', new THREE.BufferAttribute(sizes, 1))
  geometry.setAttribute('fade', new THREE.BufferAttribute(fades, 1))
  return new THREE.Points(geometry, dotMaterial())
}

/**
 * A trail of stardust: `count` points that the caller places each frame (newest first). Each point
 * fades with its age and drifts a little off the line, so the trail scatters as it grows old.
 */
export function dustTrail({ count, colour, seed = 1, size = 0.9 }) {
  const rand = seeded(seed)
  const base = new THREE.Color(colour)
  const positions = new Float32Array(count * 3)
  const tones = new Float32Array(count * 3)
  const sizes = new Float32Array(count)
  const fades = new Float32Array(count)
  const drift = new Float32Array(count * 3)
  for (let k = 0; k < count; k++) {
    const age = k / count
    tones.set([base.r, base.g, base.b], k * 3)
    sizes[k] = size * (1 - age * 0.55) * (0.7 + rand() * 0.6)
    fades[k] = Math.pow(1 - age, 1.5) * 0.9
    drift.set([(rand() - 0.5) * age, (rand() - 0.5) * age, (rand() - 0.5) * age], k * 3)
  }
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3))
  geometry.setAttribute('tone', new THREE.BufferAttribute(tones, 3))
  geometry.setAttribute('size', new THREE.BufferAttribute(sizes, 1))
  geometry.setAttribute('fade', new THREE.BufferAttribute(fades, 1))
  const points = new THREE.Points(geometry, dotMaterial())
  points.frustumCulled = false
  const pos = geometry.attributes.position
  return {
    points,
    /** Point k (0 = newest) at x, y, z; `spread` widens its drift. */
    set(k, x, y, z, spread = 1) {
      pos.setXYZ(k, x + drift[k * 3] * spread, y + drift[k * 3 + 1] * spread, z + drift[k * 3 + 2] * spread)
    },
    done() {
      pos.needsUpdate = true
    },
  }
}

/**
 * How big a planet is beside its star (his rule, Nov 28): it grows with what it holds (`weight`:
 * its technologies), but never reaches its star - at most 3/10 of the star's size (his word). Pure.
 */
export function planetRadius(weight, starRadius) {
  return starRadius * Math.min(0.3, 0.12 + 0.06 * Math.sqrt(Math.max(0, weight)))
}

const PLANET_VERTEX = `
  attribute vec3 tone;
  attribute float size;
  uniform float scale;
  uniform vec3 light;      // the star's place, in the world
  varying vec3 vTone;
  void main() {
    vec4 world = modelMatrix * vec4(position, 1.0);
    vec3 normal = normalize(mat3(modelMatrix) * position);
    // the side that faces its star is day; the far side is night, with a little light left in it
    float day = max(dot(normal, normalize(light - world.xyz)), 0.0);
    vTone = tone * (0.12 + 0.95 * pow(day, 0.8));
    vec4 mv = viewMatrix * world;
    gl_PointSize = size * scale / max(-mv.z, 0.1);
    gl_Position = projectionMatrix * mv;
  }
`
const PLANET_FRAGMENT = `
  varying vec3 vTone;
  uniform float dim;
  void main() {
    float d = length(gl_PointCoord - 0.5) * 2.0;
    if (d > 1.0) discard;
    gl_FragColor = vec4(vTone * (1.0 - d * 0.35) * dim, 1.0);
  }
`

/**
 * A planet made of particles that reads as a planet: points spread evenly over a sphere's surface
 * (so its edge is round and crisp), coloured by its `surface` (his look rules, Nov 28: planets vary) -
 * banded (soft latitude bands), gas (few wide bold bands), rocky (patchy shades), icy (pale, frosted) -
 * and lit by its star (a day side and a night side that turn as the star moves). `ring` adds a flat
 * ring of particles; `tilt` leans the whole planet. `points` is the planet to place; `uniforms.light`
 * is the star's world place.
 */
export function particlePlanet({ radius, colour, count, seed = 1, size = 1, surface = 'banded', ring = false, tilt = 0 }) {
  const rand = seeded(seed)
  const base = new THREE.Color(colour)
  const positions = new Float32Array(count * 3)
  const tones = new Float32Array(count * 3)
  const sizes = new Float32Array(count)
  const bandCount = surface === 'gas' ? 4 : 7
  const spread = surface === 'gas' ? 0.42 : 0.28
  const bands = Array.from({ length: bandCount }, () => base.clone().offsetHSL((rand() - 0.5) * 0.05, (rand() - 0.5) * 0.2, (rand() - 0.5) * spread))
  const white = new THREE.Color('#eef6ff')
  const c = new THREE.Color()
  const golden = Math.PI * (3 - Math.sqrt(5))
  for (let i = 0; i < count; i++) {
    // the golden spiral: points evenly over the sphere, none bunched at the poles
    const y = 1 - ((i + 0.5) / count) * 2
    const r = Math.sqrt(1 - y * y)
    const a = i * golden
    positions.set([Math.cos(a) * r * radius, y * radius, Math.sin(a) * r * radius], i * 3)
    const wobble = Math.sin(a * 3 + y * 5) * (surface === 'gas' ? 0.12 : 0.06)
    const band = bands[Math.max(0, Math.min(bands.length - 1, Math.floor(((y + wobble + 1) / 2) * bands.length)))]
    if (surface === 'rocky') {
      // patches: a slow noise over the sphere decides each grain's shade
      const patch = Math.sin(a * 1.7 + y * 4.1) * Math.cos(a * 0.9 - y * 2.3)
      c.copy(base).offsetHSL(0, -0.15, patch * 0.22 + (rand() - 0.5) * 0.06)
    } else if (surface === 'icy') {
      c.copy(base).lerp(white, 0.55 + (rand() - 0.5) * 0.2)
    } else {
      c.copy(band)
    }
    tones.set([c.r, c.g, c.b], i * 3)
    sizes[i] = size * (0.9 + rand() * 0.3)
  }
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3))
  geometry.setAttribute('tone', new THREE.BufferAttribute(tones, 3))
  geometry.setAttribute('size', new THREE.BufferAttribute(sizes, 1))
  const uniforms = { scale: { value: 180 }, light: { value: new THREE.Vector3() }, dim: { value: 1 } }
  const sphere = new THREE.Points(geometry, new THREE.ShaderMaterial({ uniforms, vertexShader: PLANET_VERTEX, fragmentShader: PLANET_FRAGMENT }))
  const planet = new THREE.Group()
  planet.add(sphere)
  if (ring) {
    // a flat ring of particles in the planet's own colour, a little paler
    const n = Math.round(count * 0.6)
    const rp = new Float32Array(n * 3)
    const rt = new Float32Array(n * 3)
    const rs = new Float32Array(n)
    const rf = new Float32Array(n)
    const ringTone = base.clone().lerp(white, 0.35)
    for (let i = 0; i < n; i++) {
      const ang = rand() * Math.PI * 2
      const rr = radius * (1.45 + rand() * 0.75)
      rp.set([Math.cos(ang) * rr, (rand() - 0.5) * radius * 0.04, Math.sin(ang) * rr], i * 3)
      rt.set([ringTone.r, ringTone.g, ringTone.b], i * 3)
      rs[i] = size * (0.5 + rand() * 0.4)
      rf[i] = 0.35 + rand() * 0.4
    }
    const rg = new THREE.BufferGeometry()
    rg.setAttribute('position', new THREE.BufferAttribute(rp, 3))
    rg.setAttribute('tone', new THREE.BufferAttribute(rt, 3))
    rg.setAttribute('size', new THREE.BufferAttribute(rs, 1))
    rg.setAttribute('fade', new THREE.BufferAttribute(rf, 1))
    planet.add(new THREE.Points(rg, dotMaterial()))
  }
  planet.rotation.z = tilt
  return { points: planet, uniforms }
}

const SUN_VERTEX = `
  attribute vec3 tone;
  attribute float size;
  attribute float seed;
  attribute float flare;   // 0 = on the surface; 1 = a particle streaming off it
  uniform float scale;
  uniform float time;
  uniform float radius;
  varying vec3 vTone;
  varying float vFade;
  void main() {
    vec3 dir = normalize(position);
    vec3 p = position;
    float fade = 1.0;
    if (flare > 0.5) {
      // the corona: each particle rises from the surface, drifts out and fades, then rises again
      float life = fract(time * (0.12 + seed * 0.18) + seed * 7.0);
      p = dir * radius * (1.0 + life * (0.7 + seed * 1.1));
      fade = (1.0 - life) * (1.0 - life) * 0.8;
    } else {
      // the surface seethes: each grain brightens and dims on its own beat
      fade = 0.72 + 0.28 * sin(time * (1.5 + seed * 3.0) + seed * 40.0);
    }
    vec4 mv = modelViewMatrix * vec4(p, 1.0);
    gl_PointSize = size * scale / max(-mv.z, 0.1);
    gl_Position = projectionMatrix * mv;
    vTone = tone;
    vFade = fade;
  }
`
const SUN_FRAGMENT = `
  varying vec3 vTone;
  varying float vFade;
  uniform float dim;
  void main() {
    float d = length(gl_PointCoord - 0.5) * 2.0;
    if (d > 1.0) discard;
    float a = (exp(-d * d * 5.0) + 0.15 * (1.0 - d)) * vFade * dim;
    gl_FragColor = vec4(vTone * a, a);
  }
`

const CORE_VERTEX = `
  varying vec3 vNormal;
  varying vec3 vView;
  void main() {
    vec4 mv = modelViewMatrix * vec4(position, 1.0);
    vNormal = normalize(normalMatrix * normal);
    vView = normalize(-mv.xyz);
    gl_Position = projectionMatrix * mv;
  }
`
const CORE_FRAGMENT = `
  varying vec3 vNormal;
  varying vec3 vView;
  uniform float dim;
  void main() {
    // white-hot where it faces you, deepening to gold and orange toward its edge, as a real sun does
    float facing = clamp(dot(vNormal, vView), 0.0, 1.0);
    vec3 hot = vec3(1.0, 0.97, 0.88);
    vec3 gold = vec3(1.0, 0.72, 0.25);
    vec3 ember = vec3(0.95, 0.38, 0.08);
    vec3 c = mix(ember, mix(gold, hot, pow(facing, 1.6)), smoothstep(0.0, 0.55, facing));
    gl_FragColor = vec4(c * dim, 1.0);
  }
`

/**
 * A sun made of particles that reads as a sun: a solid core (never see-through; white-hot in the
 * middle, orange at the edge), a dense, seething surface of white-gold grains over it (each flickering
 * on its own beat), and a corona of particles streaming off it and fading. `uniforms.time` drives it;
 * `points` is the whole sun (core and particles) to place and turn.
 */
export function particleSun({ radius, count, seed = 1, size = 1 }) {
  const rand = seeded(seed)
  const white = new THREE.Color('#fff8e6')
  const gold = new THREE.Color('#ffc24a')
  const ember = new THREE.Color('#ff7a1f')
  const flares = Math.round(count * 0.35)
  const total = count + flares
  const positions = new Float32Array(total * 3)
  const tones = new Float32Array(total * 3)
  const sizes = new Float32Array(total)
  const seeds = new Float32Array(total)
  const flaring = new Float32Array(total)
  const golden = Math.PI * (3 - Math.sqrt(5))
  const c = new THREE.Color()
  for (let i = 0; i < total; i++) {
    const isFlare = i >= count
    let x, y, z
    if (isFlare) {
      const u = rand() * 2 - 1
      const a = rand() * Math.PI * 2
      const s = Math.sqrt(1 - u * u)
      x = Math.cos(a) * s
      y = u
      z = Math.sin(a) * s
    } else {
      // most grains on the surface (even, by the golden spiral), a fifth filling it with light
      y = 1 - ((i + 0.5) / count) * 2
      const r = Math.sqrt(1 - y * y)
      const a = i * golden
      const depth = rand() < 0.2 ? 0.3 + rand() * 0.6 : 1
      x = Math.cos(a) * r * depth
      z = Math.sin(a) * r * depth
      y *= depth
    }
    positions.set([x * radius, y * radius, z * radius], i * 3)
    c.copy(white).lerp(gold, rand() * 0.8)
    if (isFlare || rand() < 0.12) c.lerp(ember, 0.5 + rand() * 0.4)
    tones.set([c.r, c.g, c.b], i * 3)
    sizes[i] = size * (isFlare ? 0.7 + rand() * 0.6 : 1 + rand() * 0.8)
    seeds[i] = rand()
    flaring[i] = isFlare ? 1 : 0
  }
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3))
  geometry.setAttribute('tone', new THREE.BufferAttribute(tones, 3))
  geometry.setAttribute('size', new THREE.BufferAttribute(sizes, 1))
  geometry.setAttribute('seed', new THREE.BufferAttribute(seeds, 1))
  geometry.setAttribute('flare', new THREE.BufferAttribute(flaring, 1))
  geometry.boundingSphere = new THREE.Sphere(new THREE.Vector3(), radius * 3)
  const uniforms = { scale: { value: 180 }, time: { value: 0 }, radius: { value: radius }, dim: { value: 1 } }
  const grains = new THREE.Points(geometry, new THREE.ShaderMaterial({ uniforms, vertexShader: SUN_VERTEX, fragmentShader: SUN_FRAGMENT, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending }))
  const core = new THREE.Mesh(new THREE.SphereGeometry(radius * 0.96, 32, 20), new THREE.ShaderMaterial({ uniforms: { dim: uniforms.dim }, vertexShader: CORE_VERTEX, fragmentShader: CORE_FRAGMENT }))
  const sun = new THREE.Group()
  sun.add(core, grains)
  return { points: sun, uniforms }
}

/** The renderer, the scene and its loop, its frames a second and pixels set by the quality (Deep Space's way). */
function createWorld(canvas, { ratio = 1, fps = 30 } = {}) {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: 'default' })
  let frameMs = 1000 / fps
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, ratio))
  renderer.outputColorSpace = THREE.SRGBColorSpace
  renderer.toneMapping = THREE.ACESFilmicToneMapping
  const scene = new THREE.Scene()
  const camera = new THREE.PerspectiveCamera(50, 16 / 9, 0.1, 1500)
  const updates = []
  const disposers = []
  const clock = new THREE.Clock()
  let running = true
  let disposed = false
  let last = 0
  let handle = 0
  function resize() {
    const w = canvas.clientWidth || 1280
    const h = canvas.clientHeight || 720
    renderer.setSize(w, h, false)
    camera.aspect = w / Math.max(1, h)
    camera.updateProjectionMatrix()
  }
  const observer = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(resize) : null
  observer?.observe(canvas)
  resize()
  function frame(time) {
    if (!running || disposed) return
    handle = requestAnimationFrame(frame)
    if (time - last < frameMs) return
    last = time
    const dt = Math.min(clock.getDelta(), 0.1)
    for (const update of updates) update(dt, clock.elapsedTime)
    renderer.render(scene, camera)
  }
  handle = requestAnimationFrame(frame)
  return {
    renderer,
    scene,
    camera,
    onUpdate: (fn) => updates.push(fn),
    offUpdate: (fn) => updates.splice(updates.indexOf(fn) >>> 0, 1),
    onDispose: (fn) => disposers.push(fn),
    setCost({ ratio: r = 1, fps: f = 30 } = {}) {
      frameMs = 1000 / f
      renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, r))
      resize()
    },
    setRunning(on) {
      if (!!on === running || disposed) return
      running = !!on
      cancelAnimationFrame(handle)
      if (running) {
        clock.getDelta()
        handle = requestAnimationFrame(frame)
      }
    },
    dispose() {
      if (disposed) return
      disposed = true
      running = false
      cancelAnimationFrame(handle)
      observer?.disconnect()
      for (const fn of disposers) fn()
      scene.traverse((o) => {
        o.geometry?.dispose?.()
        const mats = Array.isArray(o.material) ? o.material : o.material ? [o.material] : []
        for (const m of mats) m.dispose?.()
      })
      scene.clear()
      renderer.dispose()
      renderer.forceContextLoss?.()
    },
  }
}

/** A camera that orbits a focus point, flies smoothly to a new one, and turns on drag. */
class FlyingEye {
  constructor(camera, canvas) {
    this.camera = camera
    this.focus = new THREE.Vector3()
    this.wantFocus = new THREE.Vector3()
    this.distance = 160
    this.wantDistance = 160
    this.yaw = 0.6
    this.pitch = 0.42
    this.drift = 0.02
    this.spin = 0
    this.limits = [20, 260]
    this.drag = null
    this.canvas = canvas
  }
  flyTo(point, distance, limits) {
    this.wantFocus.copy(point)
    this.wantDistance = distance
    if (limits) this.limits = limits
  }
  pointerDown(e) {
    this.drag = { x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY }
  }
  pointerMove(e) {
    if (!this.drag) return
    const dx = e.clientX - this.drag.x
    const dy = e.clientY - this.drag.y
    this.drag.x = e.clientX
    this.drag.y = e.clientY
    this.yaw -= dx * 0.005
    this.pitch = Math.max(-0.2, Math.min(1.25, this.pitch + dy * 0.004))
    this.spin = -dx * 0.004
  }
  pointerUp(e) {
    const moved = this.drag ? Math.hypot(e.clientX - this.drag.sx, e.clientY - this.drag.sy) : 0
    this.drag = null
    return moved < CLICK_PX
  }
  wheel(e) {
    const [near, far] = this.limits
    this.wantDistance = Math.max(near, Math.min(far, this.wantDistance * (e.deltaY > 0 ? 1.12 : 0.89)))
  }
  update(dt, motion) {
    const k = 1 - Math.exp(-dt * 2.6)
    this.focus.lerp(this.wantFocus, k)
    this.distance += (this.wantDistance - this.distance) * k
    if (!this.drag) {
      this.spin *= Math.exp(-dt * 2.5)
      this.yaw += this.spin * dt * 30 + (motion ? this.drift * dt : 0)
    }
    const cp = Math.cos(this.pitch)
    this.camera.position.set(this.focus.x + Math.sin(this.yaw) * cp * this.distance, this.focus.y + Math.sin(this.pitch) * this.distance, this.focus.z + Math.cos(this.yaw) * cp * this.distance)
    this.camera.lookAt(this.focus)
  }
}

/**
 * The sky. `onPick({ kind, id, ... })` when something is clicked (null for empty space);
 * `onLabels([{ id, text, x, y, kind, selected, dim, sub }])` every frame, in canvas pixels.
 * `levels` = { universe, galaxy, star } builders (each (sky, payload) -> level).
 */
export function createSky(canvas, { universe, quality = 'medium', onPick, onLabels, levels = {} }) {
  let q = QUALITIES[quality] ?? QUALITIES.medium
  const world = createWorld(canvas, q)
  const eye = new FlyingEye(world.camera, canvas)
  const backdrop = createSpaceBackdrop(world, { palette: 'kociverse', brightness: 0.5, seed: 11 })
  const raycaster = new THREE.Raycaster()
  raycaster.params.Points = { threshold: 0.5 }
  const pointer = new THREE.Vector2()
  const projected = new THREE.Vector3()
  const sky = { world, eye, THREE, universe, get quality() { return q }, selected: null, lit: null }
  let level = null
  let levelName = ''

  function show(name, payload) {
    level?.dispose?.()
    level = null
    const build = name === 'universe' ? universeLevel : levels[name]
    if (!build) return
    level = build(sky, payload)
    levelName = name
    sky.selected = null
    if (level.enter) {
      // a new level starts from afar and the eye flies in to it
      eye.focus.copy(level.focus?.point ?? eye.focus)
      eye.distance = level.enter.distance
    }
    if (level.focus) eye.flyTo(level.focus.point, level.focus.distance, level.focus.limits)
  }

  function pick(e) {
    if (!level?.pickables?.length) return onPick?.(null)
    const rect = canvas.getBoundingClientRect()
    pointer.set(((e.clientX - rect.left) / rect.width) * 2 - 1, -((e.clientY - rect.top) / rect.height) * 2 + 1)
    raycaster.setFromCamera(pointer, world.camera)
    // an instanced mesh (many alike things in one) says which of them was hit
    const hit = raycaster.intersectObjects(level.pickables, false).find((h) => h.object.userData.pick || (h.object.userData.pickInstance && h.instanceId !== undefined))
    const picked = hit ? (hit.object.userData.pickInstance && hit.instanceId !== undefined ? hit.object.userData.pickInstance(hit.instanceId) : hit.object.userData.pick) : null
    sky.selected = picked ? `${picked.kind}:${picked.id}` : null
    level.picked?.(picked)
    onPick?.(picked)
  }

  const handlers = {
    pointerdown: (e) => {
      eye.pointerDown(e)
      canvas.setPointerCapture?.(e.pointerId)
    },
    pointermove: (e) => eye.pointerMove(e),
    pointerup: (e) => {
      if (eye.pointerUp(e)) pick(e)
    },
    wheel: (e) => {
      e.preventDefault()
      eye.wheel(e)
    },
  }
  for (const [name, fn] of Object.entries(handlers)) canvas.addEventListener(name, fn, { passive: name !== 'wheel' })

  world.onUpdate((dt, t) => {
    eye.update(dt, q.motion)
    level?.update?.(dt, q.motion ? t : 0)
    if (!onLabels || !level?.labels) return
    const w = canvas.clientWidth
    const h = canvas.clientHeight
    const out = []
    for (const l of level.labels) {
      if (l.visible && !l.visible()) continue
      projected.copy(l.at())
      projected.project(world.camera)
      if (projected.z > 1 || projected.z < -1 || Math.abs(projected.x) > 1.05 || Math.abs(projected.y) > 1.05) continue
      const key = `${l.kind}:${l.id}`
      out.push({ id: l.id, kind: l.kind, text: l.text, sub: l.sub, x: (projected.x * 0.5 + 0.5) * w, y: (-projected.y * 0.5 + 0.5) * h, selected: sky.selected === key, dim: sky.lit ? !sky.lit.has(key) : false })
    }
    onLabels(out)
  })

  /** The UNIVERSE: one swirl per galaxy, its label and its ruler count. */
  function universeLevel(sky_) {
    const group = new THREE.Group()
    const places = galaxyPlaces(sky_.universe.galaxies.length)
    const swirls = []
    const pickables = []
    const labels = []
    sky_.universe.galaxies.forEach((g, i) => {
      const place = places[i]
      const radius = galaxyRadius(rulersIn(g)) * (i === 0 ? 1.35 : 1)
      const tones = GALAXY_TONES[i % GALAXY_TONES.length]
      const holder = new THREE.Group()
      holder.position.set(place.x, place.y, place.z)
      holder.rotation.x = place.tilt
      const swirl = createSwirl({ radius, tones, count: Math.round(q.swirl / Math.max(1, sky_.universe.galaxies.length) * (i === 0 ? 1.6 : 0.85)), seed: 17 + i * 31 })
      holder.add(swirl.points)
      holder.add(glowSprite(tones[0], radius * 0.9, 0.85))
      const hit = new THREE.Mesh(new THREE.SphereGeometry(radius, 12, 8), new THREE.MeshBasicMaterial({ visible: false }))
      hit.userData.pick = { kind: 'galaxy', id: g.key, label: g.label, rulers: rulersIn(g) }
      holder.add(hit)
      group.add(holder)
      swirls.push(swirl)
      pickables.push(hit)
      const top = new THREE.Vector3(0, radius * 0.55, 0)
      labels.push({ id: g.key, kind: 'galaxy', text: g.label, sub: `${rulersIn(g)} ${rulersIn(g) === 1 ? 'ruler' : 'rulers'}`, at: () => holder.localToWorld(top.clone()) })
    })
    world.scene.add(group)
    return {
      pickables,
      labels,
      focus: { point: new THREE.Vector3(0, 0, 0), distance: 170, limits: [60, 300] },
      galaxyAt: (key) => {
        const i = sky_.universe.galaxies.findIndex((g) => g.key === key)
        return i < 0 ? null : { place: places[i], tones: GALAXY_TONES[i % GALAXY_TONES.length], radius: galaxyRadius(rulersIn(sky_.universe.galaxies[i])) * (i === 0 ? 1.35 : 1), index: i }
      },
      update(dt, t) {
        for (const s of swirls) s.uniforms.time.value = t
      },
      light(keys) {
        sky_.universe.galaxies.forEach((g, i) => (swirls[i].uniforms.dim.value = !keys || keys.has(`galaxy:${g.key}`) ? 1 : 0.18))
      },
      dispose() {
        world.scene.remove(group)
        group.traverse((o) => {
          o.geometry?.dispose?.()
          o.material?.dispose?.()
        })
      },
    }
  }

  return {
    show,
    get level() {
      return levelName
    },
    get current() {
      return level
    },
    setQuality(name) {
      q = QUALITIES[name] ?? q
      world.setCost(q)
    },
    setActive: (on) => world.setRunning(on),
    light(keys) {
      sky.lit = keys ? new Set(keys) : null
      level?.light?.(sky.lit)
    },
    universeGalaxy: (key) => (levelName === 'universe' ? level.galaxyAt(key) : null),
    dispose() {
      for (const [name, fn] of Object.entries(handlers)) canvas.removeEventListener(name, fn)
      level?.dispose?.()
      world.dispose() // the backdrop let go of its own maps through world.onDispose
    },
  }
}
