// SPACE TECH, the STAR level: one ruler's star with its planets on their orbits. A planet is one of
// the ruler's categories; it glows by how much it holds. Its books are its asteroid belt (one rock a
// book) and its technologies are its moons. Clicking a planet flies the eye to it and spreads the
// belt so each book can be clicked; a book then opens in the TECH TREE. A private planet is dark and
// unnamed, with nothing inside (his answer).
import * as THREE from 'three'
import { seeded } from '../world3d/space.js'
import { glowSprite } from './scene.js'
import { PLANET_TONES } from './galaxyLevel.js'
import { glowOf, orbitOrder } from './universe.js'

/** The orbit of planet j: its distance from the star and how fast it turns (outer ones slower). Pure. */
export function planetOrbit(j) {
  const radius = 20 + j * 7
  return { radius, speed: 0.22 / Math.sqrt(radius / 20), tilt: ((j * 37) % 11) / 100 - 0.05 }
}

/** Where rock i of n sits in a belt around its planet, spread wider when the planet is chosen. Pure. */
export function beltPlace(i, n, inner, spread, seed = 1) {
  const rand = seeded(seed * 1000 + i + 1)
  const angle = (i / Math.max(1, n)) * Math.PI * 2 + (rand() - 0.5) * 0.4
  const r = inner + rand() * spread
  return { x: Math.cos(angle) * r, y: (rand() - 0.5) * 0.35, z: Math.sin(angle) * r, angle }
}

const bandCache = new Map()
/** A planet's face: soft bands of its colour, drawn once per colour. */
function bands(tone) {
  if (bandCache.has(tone)) return bandCache.get(tone)
  const c = document.createElement('canvas')
  c.width = 64
  c.height = 128
  const g = c.getContext('2d')
  const base = new THREE.Color(tone)
  const rand = seeded(tone.length * 7 + tone.charCodeAt(1))
  for (let y = 0; y < 128; y += 4) {
    const shade = base.clone().offsetHSL((rand() - 0.5) * 0.04, (rand() - 0.5) * 0.15, (rand() - 0.5) * 0.22)
    g.fillStyle = `#${shade.getHexString()}`
    g.fillRect(0, y, 64, 4 + Math.floor(rand() * 6))
  }
  const texture = new THREE.CanvasTexture(c)
  texture.colorSpace = THREE.SRGBColorSpace
  bandCache.set(tone, texture)
  return texture
}

export function starLevel(sky, { ruler }) {
  const { world, eye } = sky
  const group = new THREE.Group()
  const pickables = []
  const labels = []
  const movers = []
  let chosenPlanet = null // the planet the eye follows
  let chosenBook = null // `${planetKey}:${ref}`

  // the star: a gold heart in a wide corona
  const corona = glowSprite('#ffcf5a', 40, 0.9)
  const heart = glowSprite('#fff7dc', 13, 1)
  const sun = new THREE.Mesh(new THREE.SphereGeometry(5, 32, 20), new THREE.MeshBasicMaterial({ color: '#ffe7a3' }))
  sun.userData.pick = { kind: 'ruler', id: ruler.id, ruler }
  group.add(corona, heart, sun)
  pickables.push(sun)
  labels.push({ id: ruler.id, kind: 'ruler', text: `♛ ${ruler.name}`, at: () => new THREE.Vector3(0, 9, 0) })

  // the same order as in the galaxy: the fullest planet innermost and fastest, its colour its own
  const planets = orbitOrder(ruler.planets).map((planet, j) => {
    const orbit = planetOrbit(j)
    const tone = planet.private ? '#2a3140' : PLANET_TONES[ruler.planets.indexOf(planet) % PLANET_TONES.length]
    const lit = glowOf(planet)
    const size = 0.45 + lit * 0.75 // small beside their sun
    const holder = new THREE.Group() // moves along the orbit; everything of the planet rides in it
    group.add(holder)
    // the orbit's faint ring
    const ring = new THREE.Mesh(new THREE.RingGeometry(orbit.radius - 0.04, orbit.radius + 0.04, 128), new THREE.MeshBasicMaterial({ color: '#6f8dff', transparent: true, opacity: 0.18, side: THREE.DoubleSide, depthWrite: false }))
    ring.rotation.x = -Math.PI / 2 + orbit.tilt
    group.add(ring)
    const body = new THREE.Mesh(new THREE.SphereGeometry(size, 32, 20), new THREE.MeshBasicMaterial({ map: planet.private ? null : bands(tone), color: planet.private ? '#1d222c' : '#ffffff' }))
    body.userData.pick = { kind: 'planet', id: planet.key, planet, ruler }
    const halo = glowSprite(tone, size * 5, planet.private ? 0.04 : 0.15 + lit * 0.5)
    holder.add(halo, body)
    pickables.push(body)

    // the belt: one rock per book
    const n = planet.books.length
    let belt = null
    const inner = size + 0.9
    if (n) {
      belt = new THREE.InstancedMesh(new THREE.IcosahedronGeometry(0.12, 0), new THREE.MeshBasicMaterial({ color: '#c9b79a' }), n)
      belt.userData.pickInstance = (i) => ({ kind: 'book', id: planet.books[i].ref, book: planet.books[i], planet, ruler })
      holder.add(belt)
      pickables.push(belt)
    }
    const dummy = new THREE.Object3D()
    let spread = 0 // 0 = close and tidy, 1 = spread for clicking
    const placeBelt = (t) => {
      if (!belt) return
      for (let i = 0; i < n; i++) {
        const p = beltPlace(i, n, inner + spread * size * 1.2, 0.9 + spread * 2.2, j + 3)
        const turn = t * 0.25
        const c = Math.cos(turn)
        const s = Math.sin(turn)
        dummy.position.set(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
        dummy.rotation.set(i, i * 1.7, t * 0.3 + i)
        const chosen = chosenBook === `${planet.key}:${planet.books[i].ref}`
        dummy.scale.setScalar((1 + spread * 1.6) * (chosen ? 2.2 : 1))
        dummy.updateMatrix()
        belt.setMatrixAt(i, dummy.matrix)
      }
      belt.instanceMatrix.needsUpdate = true
      belt.computeBoundingSphere()
    }

    // the moons: one per technology
    const moons = planet.technologies.map((tech, k) => {
      const moon = new THREE.Mesh(new THREE.SphereGeometry(0.18, 16, 12), new THREE.MeshBasicMaterial({ color: '#e9edff' }))
      moon.userData.pick = { kind: 'tech', id: tech.id, tech, planet, ruler }
      holder.add(moon, glowSprite('#cfd8ff', 0.9, 0.5))
      pickables.push(moon)
      labels.push({ id: tech.id, kind: 'tech', text: tech.title, at: () => holder.localToWorld(moon.position.clone().add(new THREE.Vector3(0, 0.8, 0))), visible: () => chosenPlanet === planet.key })
      return { moon, glow: holder.children[holder.children.length - 1], k }
    })

    const where = new THREE.Vector3()
    const start = (j * 2.399) % (Math.PI * 2) // golden-angle starts, so planets never line up
    movers.push((t, dt) => {
      const a = start + t * orbit.speed
      where.set(Math.cos(a) * orbit.radius, Math.sin(a) * orbit.radius * orbit.tilt, Math.sin(a) * orbit.radius)
      holder.position.copy(where)
      body.rotation.y = t * 0.4
      const want = chosenPlanet === planet.key ? 1 : 0
      spread += (want - spread) * Math.min(1, dt * 3)
      placeBelt(t)
      moons.forEach(({ moon, glow, k }) => {
        const m = t * (0.9 - k * 0.15) + k * 2.1
        const r = inner + 1.8 + spread * 2.4 + k * 0.6
        moon.position.set(Math.cos(m) * r, Math.sin(m * 0.7) * 0.6, Math.sin(m) * r)
        glow.position.copy(moon.position)
      })
    })
    labels.push({ id: planet.key, kind: 'planet', text: planet.private ? '' : planet.label, sub: planet.private ? '' : `${n} books`, at: () => holder.localToWorld(new THREE.Vector3(0, size + 1.2, 0)), visible: () => !planet.private })
    planet.books.forEach((book) => {
      labels.push({ id: book.ref, kind: 'book', text: book.title, at: () => {
        const i = planet.books.indexOf(book)
        const m = new THREE.Matrix4()
        belt.getMatrixAt(i, m)
        return holder.localToWorld(new THREE.Vector3().setFromMatrixPosition(m).add(new THREE.Vector3(0, 0.6, 0)))
      }, visible: () => chosenBook === `${planet.key}:${book.ref}` })
    })
    return { planet, holder, size }
  })

  world.scene.add(group)
  for (const move of movers) move(0, 1)
  const follow = new THREE.Vector3()
  return {
    pickables,
    labels,
    enter: { distance: 220 },
    focus: { point: new THREE.Vector3(0, 0, 0), distance: 90 + ruler.planets.length * 6, limits: [8, 240] },
    /** Fly to a planet (its key) and spread its belt; null flies back out to the whole star. */
    choosePlanet(key) {
      chosenPlanet = key
      chosenBook = null
      const p = planets.find((x) => x.planet.key === key)
      if (p) eye.flyTo(p.holder.position, 7 + p.size * 5, [3, 240])
      else eye.flyTo(new THREE.Vector3(0, 0, 0), 90 + ruler.planets.length * 6, [8, 240])
    },
    get chosenPlanet() {
      return chosenPlanet
    },
    picked(p) {
      if (p?.kind === 'book') chosenBook = `${p.planet.key}:${p.book.ref}`
      else if (p?.kind !== 'tech') chosenBook = null
    },
    update(dt, t) {
      for (const move of movers) move(t, dt)
      corona.material.rotation = t * 0.05
      if (chosenPlanet) {
        // the eye keeps up with the planet as it travels its orbit
        const p = planets.find((x) => x.planet.key === chosenPlanet)
        if (p) eye.wantFocus.copy(follow.copy(p.holder.position))
      }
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
