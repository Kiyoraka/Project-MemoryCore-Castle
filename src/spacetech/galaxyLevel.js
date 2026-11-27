// SPACE TECH, the GALAXY level: one country's galaxy close up. Each ruler is a star travelling around
// the galaxy along its arms, its planets (one per category) spiralling behind it on a fading trail.
// A ruler who has passed is a white dwarf: small, white and still. A member on the way to ruler is a
// faint forming cloud that brightens with their score (his answer: on the sample only until Stage 4).
import * as THREE from 'three'
import { seeded } from '../world3d/space.js'
import { GALAXY_TONES, createSwirl, glowSprite } from './scene.js'
import { glowOf } from './universe.js'

export const PLANET_TONES = ['#5aa8ff', '#7ed957', '#ff9a52', '#b07cff', '#ffd45a', '#5fe0d0', '#ff6f9a', '#9fb4ff']
const RULER_LINE = 100 // a forming member's score that would make them a ruler

/** Where a travelling star is at time t: its own orbit around the galaxy's centre. Pure. */
export function starPath(seed, R) {
  const rand = seeded(seed)
  const radius = R * (0.32 + rand() * 0.5)
  const start = rand() * Math.PI * 2
  const speed = 0.05 + rand() * 0.04 // every star turns the galaxy's way
  const bob = 0.6 + rand() * 1.2
  return (t, out = new THREE.Vector3()) => {
    const a = start + t * speed * (R / radius) ** 0.5
    return out.set(Math.cos(a) * radius, Math.sin(a * 2) * bob, Math.sin(a) * radius)
  }
}

/** How brightly a forming member's cloud shines: from faint toward lit at the ruler line. Pure. */
export function formingGlow(score) {
  return 0.15 + Math.min(1, Math.max(0, score) / RULER_LINE) * 0.6
}

export function galaxyLevel(sky, { galaxy, index = 0 }) {
  const { world } = sky
  const q = sky.quality
  const R = 46
  const tones = GALAXY_TONES[index % GALAXY_TONES.length]
  const group = new THREE.Group()
  group.rotation.x = 0.12
  const swirl = createSwirl({ radius: R, tones, count: Math.round(q.swirl * 0.75), seed: 101 + index * 13 })
  group.add(swirl.points)
  group.add(glowSprite(tones[0], R * 0.55, 0.9))

  const pickables = []
  const labels = []
  const movers = []
  galaxy.rulers.forEach((ruler, i) => {
    const path = starPath(311 + i * 47, R)
    const holder = new THREE.Group()
    group.add(holder)
    if (ruler.state === 'dwarf') {
      // still, small, white: where they stood when they went
      const at = path(0)
      const star = glowSprite('#f4f6ff', 2.4, 0.95)
      star.position.copy(at)
      star.userData.pick = { kind: 'ruler', id: ruler.id, ruler }
      holder.add(star)
      pickables.push(star)
      labels.push({ id: ruler.id, kind: 'ruler', text: ruler.name, sub: 'white dwarf', at: () => group.localToWorld(at.clone().add(new THREE.Vector3(0, 1.6, 0))) })
      return
    }
    if (ruler.forming) {
      const cloud = glowSprite('#b9a2ff', 6, formingGlow(ruler.score))
      const core = glowSprite('#ffffff', 1.2, formingGlow(ruler.score) * 0.8)
      cloud.userData.pick = { kind: 'ruler', id: ruler.id, ruler }
      holder.add(cloud, core)
      pickables.push(cloud)
      const at = new THREE.Vector3()
      movers.push((t) => {
        path(t, at)
        cloud.position.copy(at)
        core.position.copy(at)
        cloud.material.opacity = formingGlow(ruler.score) * (0.85 + 0.15 * Math.sin(t * 1.7 + i))
      })
      labels.push({ id: ruler.id, kind: 'ruler', text: ruler.name, sub: 'forming', at: () => group.localToWorld(at.clone().add(new THREE.Vector3(0, 2.6, 0))) })
      return
    }
    // a shining ruler: the star, its planets spiralling behind, the trail of where it has been
    const star = glowSprite('#ffd36b', 5, 1)
    const heart = glowSprite('#fff6d8', 1.8, 1)
    star.userData.pick = { kind: 'ruler', id: ruler.id, ruler }
    holder.add(star, heart)
    pickables.push(star)
    const planets = ruler.planets.slice(0, 8).map((p, j) => {
      const tone = p.private ? '#2b3140' : PLANET_TONES[j % PLANET_TONES.length]
      const size = 0.35 + glowOf(p) * 0.55
      const mesh = new THREE.Mesh(new THREE.SphereGeometry(size, 16, 12), new THREE.MeshBasicMaterial({ color: tone }))
      const halo = glowSprite(tone, size * 4, p.private ? 0.05 : 0.35 * glowOf(p))
      holder.add(mesh, halo)
      return { mesh, halo }
    })
    let trail = null
    const TRAIL = 48
    if (q.trails) {
      const positions = new Float32Array(TRAIL * 3)
      const colours = new Float32Array(TRAIL * 3)
      const gold = new THREE.Color('#ffcf5a')
      for (let k = 0; k < TRAIL; k++) colours.set(gold.clone().multiplyScalar(1 - k / TRAIL).toArray(), k * 3)
      const geometry = new THREE.BufferGeometry()
      geometry.setAttribute('position', new THREE.BufferAttribute(positions, 3))
      geometry.setAttribute('color', new THREE.BufferAttribute(colours, 3))
      trail = new THREE.Line(geometry, new THREE.LineBasicMaterial({ vertexColors: true, transparent: true, opacity: 0.85, blending: THREE.AdditiveBlending, depthWrite: false }))
      trail.frustumCulled = false
      holder.add(trail)
    }
    const at = new THREE.Vector3()
    const behind = new THREE.Vector3()
    const ahead = new THREE.Vector3()
    const side = new THREE.Vector3()
    const up = new THREE.Vector3()
    movers.push((t) => {
      path(t, at)
      star.position.copy(at)
      heart.position.copy(at)
      planets.forEach(({ mesh, halo }, j) => {
        const s = t - (j + 1) * 1.6
        path(s, behind)
        path(s + 0.05, ahead)
        // a little frame around the path at that point, to wind the planet around it
        const forward = ahead.sub(behind).normalize()
        side.set(0, 1, 0).cross(forward).normalize()
        up.copy(forward).cross(side).normalize()
        const turn = s * 2.2 + j * 1.1
        const wide = 1.4 + j * 0.18
        mesh.position.copy(behind).addScaledVector(side, Math.cos(turn) * wide).addScaledVector(up, Math.sin(turn) * wide)
        halo.position.copy(mesh.position)
      })
      if (trail) {
        const pos = trail.geometry.attributes.position
        for (let k = 0; k < TRAIL; k++) {
          path(t - k * 0.35, behind)
          pos.setXYZ(k, behind.x, behind.y, behind.z)
        }
        pos.needsUpdate = true
      }
    })
    labels.push({ id: ruler.id, kind: 'ruler', text: `♛ ${ruler.name}`, at: () => group.localToWorld(at.clone().add(new THREE.Vector3(0, 2.4, 0))) })
  })

  world.scene.add(group)
  for (const move of movers) move(0)
  return {
    pickables,
    labels,
    enter: { distance: 240 },
    focus: { point: new THREE.Vector3(0, 0, 0), distance: 105, limits: [30, 220] },
    update(dt, t) {
      swirl.uniforms.time.value = t
      for (const move of movers) move(t)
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
