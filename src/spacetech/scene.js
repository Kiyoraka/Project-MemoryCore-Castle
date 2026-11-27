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

const FRAME_MS = 1000 / 30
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
    gl_PointSize = size * scale / max(-mv.z, 0.1);
    gl_Position = projectionMatrix * mv;
    vTone = tone;
  }
`
const SWIRL_FRAGMENT = `
  varying vec3 vTone;
  uniform float dim;
  void main() {
    float d = length(gl_PointCoord - 0.5);
    float a = smoothstep(0.5, 0.0, d);
    gl_FragColor = vec4(vTone * a * dim, a * dim);
  }
`

/** One galaxy's swirl: `count` stars on two logarithmic arms, its core brightest. */
export function createSwirl({ radius, tones, count, seed }) {
  const rand = seeded(seed)
  const [core, arm, dust] = tones.map((t) => new THREE.Color(t))
  const radii = new Float32Array(count)
  const angles = new Float32Array(count)
  const lifts = new Float32Array(count)
  const colours = new Float32Array(count * 3)
  const sizes = new Float32Array(count)
  const c = new THREE.Color()
  for (let i = 0; i < count; i++) {
    const t = Math.pow(rand(), 0.7)
    const r = 0.4 + t * radius
    const armIndex = i % 2
    const spread = (rand() - 0.5) * (0.6 + t * 0.9)
    radii[i] = r
    angles[i] = armIndex * Math.PI + Math.log(r + 1) * 2.4 + spread
    lifts[i] = (rand() - 0.5) * (1.6 - t) * 1.2
    c.copy(core).lerp(t < 0.5 ? arm : dust, Math.min(1, t * 1.3 + (rand() - 0.5) * 0.3))
    colours.set([c.r, c.g, c.b], i * 3)
    sizes[i] = (t < 0.12 ? 2.6 : 1.2) * (0.6 + rand())
  }
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.BufferAttribute(new Float32Array(count * 3), 3))
  geometry.setAttribute('radius', new THREE.BufferAttribute(radii, 1))
  geometry.setAttribute('angle', new THREE.BufferAttribute(angles, 1))
  geometry.setAttribute('lift', new THREE.BufferAttribute(lifts, 1))
  geometry.setAttribute('tone', new THREE.BufferAttribute(colours, 3))
  geometry.setAttribute('size', new THREE.BufferAttribute(sizes, 1))
  geometry.boundingSphere = new THREE.Sphere(new THREE.Vector3(), radius + 2)
  const uniforms = { time: { value: 0 }, scale: { value: 180 }, dim: { value: 1 } }
  const material = new THREE.ShaderMaterial({ uniforms, vertexShader: SWIRL_VERTEX, fragmentShader: SWIRL_FRAGMENT, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending })
  const points = new THREE.Points(geometry, material)
  return { points, uniforms }
}

/** The renderer, the scene and its 30-frames-a-second loop (Deep Space's way). */
function createWorld(canvas) {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: 'high-performance' })
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5))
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
    if (time - last < FRAME_MS) return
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
  const world = createWorld(canvas)
  const eye = new FlyingEye(world.camera, canvas)
  let q = QUALITIES[quality] ?? QUALITIES.medium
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
    if (level.focus) eye.flyTo(level.focus.point, level.focus.distance, level.focus.limits)
  }

  function pick(e) {
    if (!level?.pickables?.length) return onPick?.(null)
    const rect = canvas.getBoundingClientRect()
    pointer.set(((e.clientX - rect.left) / rect.width) * 2 - 1, -((e.clientY - rect.top) / rect.height) * 2 + 1)
    raycaster.setFromCamera(pointer, world.camera)
    const hit = raycaster.intersectObjects(level.pickables, false).find((h) => h.object.userData.pick)
    const picked = hit?.object.userData.pick ?? null
    sky.selected = picked ? `${picked.kind}:${picked.id}` : null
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
      const radius = galaxyRadius(rulersIn(g))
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
        return i < 0 ? null : { place: places[i], tones: GALAXY_TONES[i % GALAXY_TONES.length], radius: galaxyRadius(rulersIn(sky_.universe.galaxies[i])), index: i }
      },
      update(dt, t) {
        for (const s of swirls) s.uniforms.time.value = t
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
