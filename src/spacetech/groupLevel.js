// SPACE TECH, the GROUP level (his castle, his rule - Nov 28): one of a ruler's groups opened. Its glow
// is at the centre and its ROOMS are the planets on their orbits (at most ROOMS_SHOWN, the fullest
// closest). Around each room: its moons - themes, worlds, skills and workflows of more than five blocks,
// named - and its asteroids - workflows of five blocks or fewer, small rocks unnamed until picked.
// Clicking a room flies the eye to it and spreads what circles it. A hidden room is dark and unnamed.
import * as THREE from 'three'
import { seeded } from '../world3d/space.js'
import { glowSprite } from './scene.js'
import { lookedPlanet } from './surfaces.js'
import { ROOMS_SHOWN, circling, glowOf, planetLook, shownAndMore } from './universe.js'

/** The orbit of room j around its group: further out and slower for each. Pure. */
export function roomOrbit(j) {
  const radius = 16 + j * 6.5
  return { radius, speed: 0.24 / Math.sqrt(radius / 16), tilt: ((j * 37) % 11) / 100 - 0.05 }
}

/** Where moon k circles its room: further out for each, and wider when the room is chosen. Pure. */
export function moonOrbit(k, inner, spread) {
  return { radius: inner + 1.2 + spread * 2.4 + k * (0.6 + spread * 0.5), speed: 0.9 - Math.min(0.6, k * 0.12), start: k * 2.1 }
}

/** Where asteroid i of n sits in its room's belt, spread wider when the room is chosen. Pure. */
export function asteroidPlace(i, n, inner, spread, seed = 1) {
  const rand = seeded(seed * 1000 + i + 1)
  const angle = (i / Math.max(1, n)) * Math.PI * 2 + (rand() - 0.5) * 0.5
  const r = inner + 0.5 + rand() * (0.6 + spread * 1.6) + spread * 1.2
  return { x: Math.cos(angle) * r, y: (rand() - 0.5) * 0.3, z: Math.sin(angle) * r }
}

export function groupLevel(sky, { ruler, group }) {
  const { world, eye } = sky
  const root = new THREE.Group()
  const pickables = []
  const labels = []
  const movers = []
  let chosenRoom = null
  let chosenItem = null // `${roomKey}:${itemId}`

  // the group's own glow at the centre, in its look's colour
  const look = planetLook(ruler.id, group.key, group.private)
  const halo = glowSprite(look.colour, 34, 0.55)
  const heart = glowSprite('#ffffff', 9, 0.8)
  const core = new THREE.Mesh(new THREE.SphereGeometry(4, 24, 16), new THREE.MeshBasicMaterial({ visible: false }))
  core.userData.pick = { kind: 'group', id: group.key, group, ruler }
  root.add(halo, heart, core)
  pickables.push(core)
  labels.push({ id: group.key, kind: 'group', text: group.label, at: () => new THREE.Vector3(0, 7, 0) })

  const { shown } = shownAndMore(group.rooms, ROOMS_SHOWN)
  const rooms = shown.map((room, j) => {
    const orbit = roomOrbit(j)
    const roomLook = planetLook(ruler.id, room.key, room.private)
    const lit = glowOf(room)
    const size = 0.45 + lit * 0.75
    const holder = new THREE.Group()
    root.add(holder)
    const ring = new THREE.Mesh(new THREE.RingGeometry(orbit.radius - 0.04, orbit.radius + 0.04, 128), new THREE.MeshBasicMaterial({ color: '#6f8dff', transparent: true, opacity: 0.16, side: THREE.DoubleSide, depthWrite: false }))
    ring.rotation.x = -Math.PI / 2 + orbit.tilt
    root.add(ring)
    const planet = lookedPlanet(roomLook, size, room.private)
    planet.body.userData.pick = { kind: 'room', id: room.key, room, group, ruler }
    holder.add(glowSprite(roomLook.colour, size * 5, room.private ? 0.04 : 0.15 + lit * 0.45), planet.holder)
    pickables.push(planet.body)

    const { moons, asteroids } = circling(room)
    const inner = size + 0.6
    let spread = 0
    const moonParts = moons.map((item, k) => {
      const moon = new THREE.Mesh(new THREE.SphereGeometry(0.22, 16, 12), new THREE.MeshBasicMaterial({ color: '#e9edff' }))
      moon.userData.pick = { kind: 'item', id: item.id, item, room, group, ruler, circles: 'moon' }
      const glow = glowSprite('#cfd8ff', 1.1, 0.55)
      holder.add(moon, glow)
      pickables.push(moon)
      labels.push({ id: item.id, kind: 'item', text: item.title, at: () => holder.localToWorld(moon.position.clone().add(new THREE.Vector3(0, 0.7, 0))), visible: () => chosenRoom === room.key })
      return { moon, glow, k, item }
    })
    // the asteroids: one instanced mesh of small rocks, each named only when picked
    let belt = null
    if (asteroids.length) {
      belt = new THREE.InstancedMesh(new THREE.IcosahedronGeometry(0.1, 0), new THREE.MeshBasicMaterial({ color: '#b9ab94' }), asteroids.length)
      belt.userData.pickInstance = (i) => ({ kind: 'item', id: asteroids[i].id, item: asteroids[i], room, group, ruler, circles: 'asteroid' })
      holder.add(belt)
      pickables.push(belt)
      asteroids.forEach((item, i) => {
        labels.push({ id: item.id, kind: 'item', text: item.title, at: () => {
          const m = new THREE.Matrix4()
          belt.getMatrixAt(i, m)
          return holder.localToWorld(new THREE.Vector3().setFromMatrixPosition(m).add(new THREE.Vector3(0, 0.5, 0)))
        }, visible: () => chosenItem === `${room.key}:${item.id}` })
      })
    }
    const dummy = new THREE.Object3D()
    const where = new THREE.Vector3()
    const start = (j * 2.399) % (Math.PI * 2)
    movers.push((t, dt) => {
      const a = start + t * orbit.speed
      where.set(Math.cos(a) * orbit.radius, Math.sin(a) * orbit.radius * orbit.tilt, Math.sin(a) * orbit.radius)
      holder.position.copy(where)
      planet.body.rotation.y = t * 0.4
      spread += ((chosenRoom === room.key ? 1 : 0) - spread) * Math.min(1, dt * 3)
      moonParts.forEach(({ moon, glow, k, item }) => {
        const o = moonOrbit(k, inner, spread)
        const m = o.start + t * o.speed
        moon.position.set(Math.cos(m) * o.radius, Math.sin(m * 0.7) * 0.5, Math.sin(m) * o.radius)
        moon.scale.setScalar(chosenItem === `${room.key}:${item.id}` ? 1.8 : 1)
        glow.position.copy(moon.position)
      })
      if (belt) {
        const turn = t * 0.2
        const c = Math.cos(turn)
        const s = Math.sin(turn)
        asteroids.forEach((item, i) => {
          const p = asteroidPlace(i, asteroids.length, inner, spread, j + 7)
          dummy.position.set(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
          dummy.rotation.set(i, i * 1.7, t * 0.3 + i)
          dummy.scale.setScalar((1 + spread) * (chosenItem === `${room.key}:${item.id}` ? 2.4 : 1))
          dummy.updateMatrix()
          belt.setMatrixAt(i, dummy.matrix)
        })
        belt.instanceMatrix.needsUpdate = true
        belt.computeBoundingSphere()
      }
    })
    labels.push({ id: room.key, kind: 'room', text: room.private ? '' : room.label, sub: room.private ? '' : `${moons.length} moons · ${asteroids.length} small`, at: () => holder.localToWorld(new THREE.Vector3(0, size + 1.2, 0)), visible: () => !room.private })
    return { room, holder, size }
  })

  world.scene.add(root)
  for (const move of movers) move(0, 1)
  const far = 80 + rooms.length * 5
  return {
    pickables,
    labels,
    enter: { distance: 200 },
    focus: { point: new THREE.Vector3(0, 0, 0), distance: far, limits: [3, 240] },
    /** Fly to a room and spread what circles it; null flies back out to the whole group. */
    chooseRoom(key) {
      chosenRoom = key
      chosenItem = null
      const r = rooms.find((x) => x.room.key === key)
      if (r) eye.flyTo(r.holder.position, 7 + r.size * 5, [3, 240])
      else eye.flyTo(new THREE.Vector3(0, 0, 0), far, [3, 240])
    },
    picked(p) {
      chosenItem = p?.kind === 'item' ? `${p.room.key}:${p.item.id}` : null
    },
    update(dt, t) {
      for (const move of movers) move(t, dt)
      if (chosenRoom) {
        const r = rooms.find((x) => x.room.key === chosenRoom)
        if (r) eye.wantFocus.copy(r.holder.position)
      }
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
