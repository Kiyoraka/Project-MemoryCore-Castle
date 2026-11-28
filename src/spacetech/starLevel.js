// SPACE TECH, the STAR level: one ruler's sun with their GROUPS on their orbits (his castle, his rule -
// Nov 28): the groups as their own Castle arranges its rooms, at most GROUPS_SHOWN, the fullest closest,
// each in its own look. Clicking a group opens it (the GROUP level), where its rooms are the planets.
// A hidden group is dark and unnamed, with nothing inside.
import * as THREE from 'three'
import { glowSprite } from './scene.js'
import { lookedPlanet } from './surfaces.js'
import { GROUPS_SHOWN, glowOf, planetLook, shownAndMore } from './universe.js'

/** The orbit of group j: its distance from the sun and how fast it turns (outer ones slower). Pure. */
export function planetOrbit(j) {
  const radius = 20 + j * 7
  return { radius, speed: 0.22 / Math.sqrt(radius / 20), tilt: ((j * 37) % 11) / 100 - 0.05 }
}

export function starLevel(sky, { ruler }) {
  const { world } = sky
  const root = new THREE.Group()
  const pickables = []
  const labels = []
  const movers = []

  // the sun: a gold heart in a wide corona
  const corona = glowSprite('#ffcf5a', 40, 0.9)
  const heart = glowSprite('#fff7dc', 13, 1)
  const sun = new THREE.Mesh(new THREE.SphereGeometry(5, 32, 20), new THREE.MeshBasicMaterial({ color: '#ffe7a3' }))
  sun.userData.pick = { kind: 'ruler', id: ruler.id, ruler }
  root.add(corona, heart, sun)
  pickables.push(sun)
  labels.push({ id: ruler.id, kind: 'ruler', text: `♛ ${ruler.name}`, at: () => new THREE.Vector3(0, 9, 0) })

  const { shown } = shownAndMore(ruler.groups, GROUPS_SHOWN)
  shown.forEach((group, j) => {
    const orbit = planetOrbit(j)
    const look = planetLook(ruler.id, group.key, group.private)
    const lit = glowOf(group)
    const size = 0.7 + lit * 1.0 // small beside the sun, never past 3/10 of it
    const holder = new THREE.Group()
    root.add(holder)
    const ring = new THREE.Mesh(new THREE.RingGeometry(orbit.radius - 0.04, orbit.radius + 0.04, 128), new THREE.MeshBasicMaterial({ color: '#6f8dff', transparent: true, opacity: 0.18, side: THREE.DoubleSide, depthWrite: false }))
    ring.rotation.x = -Math.PI / 2 + orbit.tilt
    root.add(ring)
    const planet = lookedPlanet(look, size, group.private)
    planet.body.userData.pick = { kind: 'group', id: group.key, group, ruler }
    holder.add(glowSprite(look.colour, size * 5, group.private ? 0.04 : 0.15 + lit * 0.5), planet.holder)
    pickables.push(planet.body)
    const where = new THREE.Vector3()
    const start = (j * 2.399) % (Math.PI * 2)
    movers.push((t) => {
      const a = start + t * orbit.speed
      where.set(Math.cos(a) * orbit.radius, Math.sin(a) * orbit.radius * orbit.tilt, Math.sin(a) * orbit.radius)
      holder.position.copy(where)
      planet.body.rotation.y = t * 0.3
    })
    const count = group.rooms.length
    labels.push({ id: group.key, kind: 'group', text: group.private ? '' : group.label, sub: group.private ? '' : `${count} ${count === 1 ? 'room' : 'rooms'}`, at: () => holder.localToWorld(new THREE.Vector3(0, size + 1.4, 0)), visible: () => !group.private })
  })

  world.scene.add(root)
  for (const move of movers) move(0)
  return {
    pickables,
    labels,
    enter: { distance: 220 },
    focus: { point: new THREE.Vector3(0, 0, 0), distance: 90 + shown.length * 7, limits: [8, 240] },
    update(dt, t) {
      for (const move of movers) move(t)
      corona.material.rotation = t * 0.05
    },
    dispose() {
      world.scene.remove(root)
      root.traverse((o) => {
        o.geometry?.dispose?.()
        o.material?.dispose?.()
      })
    },
  }
}
