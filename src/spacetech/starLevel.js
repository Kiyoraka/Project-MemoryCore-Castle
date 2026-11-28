// SPACE TECH, the STAR level: one ruler's star with its planets on their orbits. A planet is one of
// the ruler's categories of TECHNOLOGY and its moons are the technologies in it (settled Nov 28: books
// are not in the sky). A planet glows by how much it holds. Clicking a planet flies the eye to it and
// spreads its moons so each can be clicked. A private planet is dark and unnamed, with nothing inside.
import * as THREE from 'three'
import { seeded } from '../world3d/space.js'
import { glowSprite } from './scene.js'
import { PLANET_TONES } from './galaxyLevel.js'
import { circling, glowOf, orbitOrder, roomsOf } from './universe.js'

/** The orbit of planet j: its distance from the star and how fast it turns (outer ones slower). Pure. */
export function planetOrbit(j) {
  const radius = 20 + j * 7
  return { radius, speed: 0.22 / Math.sqrt(radius / 20), tilt: ((j * 37) % 11) / 100 - 0.05 }
}

/** Where moon k circles its planet: further out for each, and wider when the planet is chosen. Pure. */
export function moonOrbit(k, inner, spread) {
  return { radius: inner + 1.2 + spread * 2.4 + k * (0.6 + spread * 0.5), speed: 0.9 - Math.min(0.6, k * 0.12), start: k * 2.1 }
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
  let chosenTech = null // `${planetKey}:${techId}`

  // the star: a gold heart in a wide corona
  const corona = glowSprite('#ffcf5a', 40, 0.9)
  const heart = glowSprite('#fff7dc', 13, 1)
  const sun = new THREE.Mesh(new THREE.SphereGeometry(5, 32, 20), new THREE.MeshBasicMaterial({ color: '#ffe7a3' }))
  sun.userData.pick = { kind: 'ruler', id: ruler.id, ruler }
  group.add(corona, heart, sun)
  pickables.push(sun)
  labels.push({ id: ruler.id, kind: 'ruler', text: `♛ ${ruler.name}`, at: () => new THREE.Vector3(0, 9, 0) })

  // the same order as in the galaxy: the fullest planet innermost and fastest, its colour its own
  const rooms = roomsOf(ruler)
  const planets = orbitOrder(rooms).map((planet, j) => {
    const orbit = planetOrbit(j)
    const tone = planet.private ? '#2a3140' : PLANET_TONES[rooms.indexOf(planet) % PLANET_TONES.length]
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

    // the moons: one per technology
    const inner = size + 0.6
    let spread = 0 // 0 = close, 1 = spread for clicking when the planet is chosen
    const moons = circling(planet).moons.map((tech, k) => {
      const moon = new THREE.Mesh(new THREE.SphereGeometry(0.22, 16, 12), new THREE.MeshBasicMaterial({ color: '#e9edff' }))
      moon.userData.pick = { kind: 'tech', id: tech.id, tech, planet, ruler }
      const glow = glowSprite('#cfd8ff', 1.1, 0.55)
      holder.add(moon, glow)
      pickables.push(moon)
      labels.push({ id: tech.id, kind: 'tech', text: tech.title, at: () => holder.localToWorld(moon.position.clone().add(new THREE.Vector3(0, 0.7, 0))), visible: () => chosenPlanet === planet.key })
      return { moon, glow, k, tech }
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
      moons.forEach(({ moon, glow, k, tech }) => {
        const o = moonOrbit(k, inner, spread)
        const m = o.start + t * o.speed
        moon.position.set(Math.cos(m) * o.radius, Math.sin(m * 0.7) * 0.5, Math.sin(m) * o.radius)
        moon.scale.setScalar(chosenTech === `${planet.key}:${tech.id}` ? 1.8 : 1)
        glow.position.copy(moon.position)
      })
    })
    const count = circling(planet).moons.length
    labels.push({ id: planet.key, kind: 'planet', text: planet.private ? '' : planet.label, sub: planet.private ? '' : `${count} ${count === 1 ? 'technology' : 'technologies'}`, at: () => holder.localToWorld(new THREE.Vector3(0, size + 1.2, 0)), visible: () => !planet.private })
    return { planet, holder, size }
  })

  world.scene.add(group)
  for (const move of movers) move(0, 1)
  const follow = new THREE.Vector3()
  return {
    pickables,
    labels,
    enter: { distance: 220 },
    focus: { point: new THREE.Vector3(0, 0, 0), distance: 90 + rooms.length * 6, limits: [8, 240] },
    /** Fly to a planet (its key) and spread its moons; null flies back out to the whole star. */
    choosePlanet(key) {
      chosenPlanet = key
      chosenTech = null
      const p = planets.find((x) => x.planet.key === key)
      if (p) eye.flyTo(p.holder.position, 7 + p.size * 5, [3, 240])
      else eye.flyTo(new THREE.Vector3(0, 0, 0), 90 + rooms.length * 6, [8, 240])
    },
    get chosenPlanet() {
      return chosenPlanet
    },
    picked(p) {
      chosenTech = p?.kind === 'tech' ? `${p.planet.key}:${p.tech.id}` : null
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
