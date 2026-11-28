// SPACE TECH, the GALAXY level: one country's galaxy close up. Each ruler is a star travelling around
// the galaxy along its arms, its planets (one per category) spiralling behind it on a fading trail.
// A ruler who has passed is a white dwarf: small, white and still. A member on the way to ruler is a
// faint forming cloud that brightens with their score (his answer: on the sample only until Stage 4).
import * as THREE from 'three'
import { seeded } from '../world3d/space.js'
import { GALAXY_TONES, createSwirl, dustTrail, glowSprite, particlePlanet, particleSun, planetRadius } from './scene.js'
import { GROUPS_SHOWN, planetLook, rulerWeight, shownAndMore, sunGrowth, sunSpeed, weightOf } from './universe.js'

export const PLANET_TONES = ['#5aa8ff', '#7ed957', '#ff9a52', '#b07cff', '#ffd45a', '#5fe0d0', '#ff6f9a', '#9fb4ff']
const RULER_LINE = 100 // a forming member's score that would make them a ruler
const TRAIL = 140 // points along each planet's trail
const TRAIL_STEP = 0.07 // seconds between them: about ten seconds of where it has been

/** Where a travelling star is at time t: its own orbit around the galaxy's centre. Pure. */
export function starPath(seed, R, pace = 1) {
  const rand = seeded(seed)
  const radius = R * (0.32 + rand() * 0.5)
  const start = rand() * Math.PI * 2
  const speed = 0.05 + rand() * 0.04 // every star turns the galaxy's way
  const bob = 0.6 + rand() * 1.2
  return (t, out = new THREE.Vector3()) => {
    const a = start + t * speed * pace * (R / radius) ** 0.5
    return out.set(Math.cos(a) * radius, Math.sin(a * 2) * bob, Math.sin(a) * radius)
  }
}

/**
 * How big each ruler's system is drawn in a galaxy of `rulers` stars (his word, Nov 28: "it grow
 * smaller for whole ruler when many ruler coming in"): full size up to six rulers, then smaller as
 * the galaxy fills, never below a fifth. Pure.
 */
export function systemScale(rulers) {
  return Math.max(0.2, Math.min(1, Math.sqrt(6 / Math.max(1, rulers))))
}

/**
 * Planet j's circle around its travelling star: its distance (times the system's scale), how fast it
 * goes round (inner ones faster; the speed does not change with the scale, so the coils keep their
 * shape) and where it starts. Pure.
 */
export function planetCircle(j, scale = 1, growth = 1) {
  const radius = 1.1 + j * 0.55
  // a bigger sun pushes the innermost orbit out with it, so no planet circles inside its sun
  return { radius: (radius + (growth - 1) * 0.85) * scale, speed: 2.4 / Math.pow(radius, 1.5), start: (j * 2.399) % (Math.PI * 2) }
}

/** The plane a star's planets circle in: tilted well away from the galaxy's, so the coils open up. Pure. */
export function orbitPlane(i) {
  const tilt = 0.9 + ((i * 0.37) % 0.4) // about 52 to 75 degrees
  const turn = i * 1.3
  const u = new THREE.Vector3(Math.cos(turn), 0, Math.sin(turn))
  const v = new THREE.Vector3(-Math.sin(turn) * Math.cos(tilt), Math.sin(tilt), Math.cos(turn) * Math.cos(tilt))
  return { u, v }
}

/** Where a planet is at time t: its star's place then, plus its place on its circle then. Pure. */
export function planetAt(path, plane, orbit, t, out = new THREE.Vector3(), scratch = new THREE.Vector3()) {
  path(t, out)
  const a = orbit.start + t * orbit.speed
  scratch.copy(plane.u).multiplyScalar(Math.cos(a) * orbit.radius)
  out.add(scratch)
  scratch.copy(plane.v).multiplyScalar(Math.sin(a) * orbit.radius)
  return out.add(scratch)
}

/** How brightly a forming member's cloud shines: from faint toward lit at the ruler line. Pure. */
export function formingGlow(score) {
  return 0.15 + Math.min(1, Math.max(0, score) / RULER_LINE) * 0.6
}

export function galaxyLevel(sky, { galaxy, index = 0 }) {
  const { world, eye } = sky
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
  const scale = systemScale(galaxy.rulers.filter((r) => !r.forming).length)
  const starAt = new Map() // ruler id -> where its star is now (shining rulers)
  let followed = null // the star the eye rides beside, as in his video
  let locked = false // the eye has reached it: from then on it never falls behind, even after a pause
  galaxy.rulers.forEach((ruler, i) => {
    const total = rulerWeight(ruler)
    const path = starPath(311 + i * 47, R, ruler.state === 'dwarf' ? 1 : sunSpeed(ruler.commitsYear))
    const holder = new THREE.Group()
    holder.userData.ruler = ruler.id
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
    // a shining ruler, as a real solar system moves (his video, Nov 28): the star travels on, each
    // planet circles it on its own orbit (the fullest closest and fastest), and because the star keeps
    // moving each planet's trail of stardust winds into a coil behind it. Star, planets and trails
    // are all particles; a planet grows with its technologies but never reaches its star.
    const growth = sunGrowth(total)
    const starRadius = 0.85 * scale * growth
    // the sun: a seething surface of white-gold grains with its corona streaming off it
    const sun = particleSun({ radius: starRadius, count: 900, seed: 900 + i, size: 0.75 * scale })
    const star = sun.points
    const corona = glowSprite('#ffc94d', 4.2 * scale, 0.45)
    const hit = new THREE.Mesh(new THREE.SphereGeometry(starRadius * 1.8, 10, 8), new THREE.MeshBasicMaterial({ visible: false }))
    hit.userData.pick = { kind: 'ruler', id: ruler.id, ruler }
    holder.add(corona, star, hit)
    pickables.push(hit)
    // the sun leaves its own trail of golden stardust along the road it has travelled
    const sunTrail = q.trails ? dustTrail({ count: TRAIL, colour: '#ffcf6a', seed: 1400 + i, size: 2.2 * scale }) : null
    if (sunTrail) holder.add(sunTrail.points)
    const plane = orbitPlane(i)
    // from far away a sun shows its ruler's GROUPS (his castle, his rule), at most GROUPS_SHOWN of them
    const { shown } = shownAndMore(ruler.groups, GROUPS_SHOWN)
    const planets = shown.map((p, j) => {
      const look = planetLook(ruler.id, p.key, p.private)
      const tone = look.colour
      const weight = weightOf(p)
      const radius = planetRadius(weight, starRadius)
      // a group's body: grains over a round surface in its own look, a day side facing its star
      const planet = particlePlanet({ radius, colour: tone, count: Math.round(Math.min(520, 160 + weight * 20)), seed: 1200 + i * 31 + j, size: 0.32 * scale, surface: look.surface, ring: look.ring, tilt: look.tilt })
      const body = planet.points
      holder.add(body)
      const trail = q.trails ? dustTrail({ count: TRAIL, colour: p.private ? '#5a6275' : new THREE.Color(tone).lerp(new THREE.Color('#ffffff'), 0.45), seed: 1500 + i * 31 + j, size: 1.5 * scale }) : null
      if (trail) holder.add(trail.points)
      return { body, light: planet.uniforms.light.value, trail, orbit: planetCircle(j, scale, growth) }
    })
    const at = new THREE.Vector3()
    starAt.set(ruler.id, at)
    const was = new THREE.Vector3()
    const spot = new THREE.Vector3()
    movers.push((t) => {
      path(t, at)
      star.position.copy(at)
      star.rotation.y = t * 0.15
      sun.uniforms.time.value = t
      corona.position.copy(at)
      hit.position.copy(at)
      const sunInWorld = group.localToWorld(at.clone())
      if (sunTrail) {
        for (let k = 0; k < TRAIL; k++) {
          path(t - k * TRAIL_STEP, spot)
          sunTrail.set(k, spot.x, spot.y, spot.z, scale * 0.6)
        }
        sunTrail.done()
      }
      for (const p of planets) {
        planetAt(path, plane, p.orbit, t, p.body.position, was)
        p.body.rotation.y = t * 0.5
        p.light.copy(sunInWorld)
        if (!p.trail) continue
        // the trail is where the planet really was: the star then, plus the planet's place on its orbit then
        for (let k = 0; k < TRAIL; k++) {
          planetAt(path, plane, p.orbit, t - k * TRAIL_STEP, spot, was)
          p.trail.set(k, spot.x, spot.y, spot.z, scale)
        }
        p.trail.done()
      }
    })
    labels.push({ id: ruler.id, kind: 'ruler', text: `♛ ${ruler.name}`, at: () => group.localToWorld(at.clone().add(new THREE.Vector3(0, 2.4 * scale + 0.6, 0))) })
  })

  world.scene.add(group)
  for (const move of movers) move(0)
  return {
    pickables,
    labels,
    enter: { distance: 240 },
    focus: { point: new THREE.Vector3(0, 0, 0), distance: 105, limits: [30, 220] },
    /** A search: the rulers who hold the word stay; the others fade back. */
    light(keys) {
      for (const h of group.children) {
        if (!h.userData.ruler) continue
        const on = !keys || keys.has(`ruler:${h.userData.ruler}`)
        h.traverse((o) => {
          if (!o.material) return
          // particle bodies and trails fade through their own `dim`; sprites through their opacity
          if (o.material.uniforms?.dim) return void (o.material.uniforms.dim.value = on ? 1 : 0.15)
          if (o.material.userData.baseOpacity === undefined) o.material.userData.baseOpacity = o.material.opacity ?? 1
          o.material.transparent = true
          o.material.opacity = o.material.userData.baseOpacity * (on ? 1 : 0.15)
        })
      }
    },
    /** A shining star clicked: the eye flies close and rides beside it; empty space flies back out. */
    picked(p) {
      const at = p?.kind === 'ruler' ? starAt.get(p.id) : null
      followed = at ?? null
      locked = false
      if (at) eye.flyTo(group.localToWorld(at.clone()), 10 * scale + 2, [2, 220])
      else if (!p) eye.flyTo(new THREE.Vector3(0, 0, 0), 105, [30, 220])
    },
    update(dt, t) {
      swirl.uniforms.time.value = t
      for (const move of movers) move(t)
      if (followed) {
        // a fast sun (a year of many commits) outruns an easy follow: once the eye has reached it, it rides locked beside it
        const target = group.localToWorld(followed.clone())
        eye.wantFocus.copy(target)
        if (locked || eye.focus.distanceTo(target) < 8) {
          locked = true
          eye.focus.copy(target)
        }
      }
      // beside a star the galaxy steps back, so the system in front of it reads clearly
      const wantDim = followed ? 0.6 : 1
      swirl.uniforms.dim.value += (wantDim - swirl.uniforms.dim.value) * Math.min(1, dt * 2.5)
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
