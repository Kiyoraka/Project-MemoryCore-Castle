// A planet's face for the near views (the star and the group levels), drawn once per look on a canvas:
// banded, gas (few wide bold bands), rocky (patchy), icy (pale and frosted). The look itself comes from
// planetLook (universe.js), so a planet looks the same on every visit and at every level.
import * as THREE from 'three'
import { seeded } from '../world3d/space.js'

const cache = new Map()

export function surfaceTexture(look) {
  const key = `${look.colour}/${look.surface}`
  if (cache.has(key)) return cache.get(key)
  const c = document.createElement('canvas')
  c.width = 128
  c.height = 128
  const g = c.getContext('2d')
  const base = new THREE.Color(look.colour)
  const rand = seeded(key.length * 13 + key.charCodeAt(1) + key.charCodeAt(key.length - 1))
  const paint = (colour, x, y, w, h) => {
    g.fillStyle = `#${colour.getHexString()}`
    g.fillRect(x, y, w, h)
  }
  if (look.surface === 'rocky') {
    paint(base.clone().offsetHSL(0, -0.15, -0.1), 0, 0, 128, 128)
    for (let i = 0; i < 260; i++) {
      const r = 2 + rand() * 9
      g.fillStyle = `#${base.clone().offsetHSL(0, -0.15, (rand() - 0.5) * 0.35).getHexString()}`
      g.beginPath()
      g.arc(rand() * 128, rand() * 128, r, 0, Math.PI * 2)
      g.fill()
    }
  } else if (look.surface === 'icy') {
    const white = new THREE.Color('#eef6ff')
    for (let y = 0; y < 128; y += 3) paint(base.clone().lerp(white, 0.5 + (rand() - 0.5) * 0.3), 0, y, 128, 3)
  } else {
    const gas = look.surface === 'gas'
    for (let y = 0; y < 128; ) {
      const h = gas ? 10 + Math.floor(rand() * 18) : 4 + Math.floor(rand() * 6)
      paint(base.clone().offsetHSL((rand() - 0.5) * 0.04, (rand() - 0.5) * 0.15, (rand() - 0.5) * (gas ? 0.4 : 0.22)), 0, y, 128, h)
      y += h
    }
  }
  const texture = new THREE.CanvasTexture(c)
  texture.colorSpace = THREE.SRGBColorSpace
  cache.set(key, texture)
  return texture
}

/** A planet for the near views: its surface, its ring if its look has one, its tilt. */
export function lookedPlanet(look, size, hidden) {
  const holder = new THREE.Group()
  const body = new THREE.Mesh(new THREE.SphereGeometry(size, 32, 20), new THREE.MeshBasicMaterial({ map: hidden ? null : surfaceTexture(look), color: hidden ? '#1d222c' : '#ffffff' }))
  holder.add(body)
  if (look.ring && !hidden) {
    const ring = new THREE.Mesh(
      new THREE.RingGeometry(size * 1.45, size * 2.2, 64),
      new THREE.MeshBasicMaterial({ color: new THREE.Color(look.colour).lerp(new THREE.Color('#ffffff'), 0.35), transparent: true, opacity: 0.45, side: THREE.DoubleSide, depthWrite: false }),
    )
    ring.rotation.x = -Math.PI / 2
    holder.add(ring)
  }
  holder.rotation.z = look.tilt
  return { holder, body }
}
