<script setup>
// The Cockpit's scene: v9's sky (the approved prototype, ported as it is) with a fighter's HUD over it.
// A nebula drawn by a shader that swirls and stretches round the crosshair as the ship speeds up,
// far stars, dust streaming past in a spiral, a lens flare from a sun just past the right edge, the
// ship's roll in waves (the whole sky turns), acceleration, asteroid hits (ripple, red tint, shake,
// "IMPACT DETECTED") and the pitch ladder, bank arc and speed and altitude tapes. 30 frames a second
// at most; it rests off HOME, with the window hidden or another window in front, and holds one still
// frame while Moving wallpapers is off or Windows asks for less motion (no hits, no shake, no blink).
// A lost graphics context (a GPU reset, sleep and resume) is rebuilt when the card gives it back.
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import * as THREE from 'three'
import Cards from './Cards.vue'
import { frameOf, layout, patch, quad, toScreen } from './layout.js'
import { createSfx } from './sfx.js'
import { getSettings } from '../../../api/castle.js'
import { musicFrom } from '../../../components/music.js'
import { FIRST_WAVE, hullAfterHit, nextGap, rollWave, shouldRun, steer, sunOnScreen } from './cockpit.js'

const props = defineProps({
  theme: { type: Object, default: null },
  visible: { type: Boolean, default: true },
  enabled: { type: Boolean, default: false },
  sound: { type: Boolean, default: false },
})

const box = ref(null)
const sky = ref(null)
const hud = ref(null)
const tintEl = ref(null)
const alert = ref(false)
const hull = ref(100)
const awake = ref(document.visibilityState === 'visible')
// in front: Castle's window is the one being used (SpaceTech's rule)
const focused = ref(document.hasFocus())
// Windows' "show animations" off: the sky is drawn once and holds still
const calmQuery = window.matchMedia?.('(prefers-reduced-motion: reduce)')
const calm = ref(calmQuery?.matches ?? false)
// the graphics card took the context away (a GPU reset, sleep and resume) until it gives it back
const lost = ref(false)
const size = ref({ w: 1, h: 1 })
// the alert sits in the gap under the gauges card, above the pitch ladder (DHelm: overlapping nothing)
const alertTop = ref(0)
const ALERT_H = 32
const hitOn = ref(false)
const chatUp = ref(false)
let hitTimer = 0
// the event sounds: only with Wallpaper sounds on, HOME showing and the window visible and in front
const sfx = createSfx()
const heard = () => props.sound && props.visible && awake.value && focused.value
const onMusic = (e) => typeof e.detail?.volume === 'number' && sfx.setVolume(e.detail.volume)
const onPress = () => sfx.wake()

const FRAME_MS = 1000 / 30
const DUST = 1200
const HUD_LINE = 'rgba(140, 240, 255, 0.85)'
const DIGITS = '"Cockpit Digits", ui-monospace, monospace'
const LABELS = 'system-ui, -apple-system, "Segoe UI", sans-serif'

let renderer = null
let nebula = null
let bgScene = null
let bgCamera = null
let scene = null
let camera = null
let stars = null
let dustLines = null
let dustPos = null
let dustSeed = null
let observer = null
let handle = 0
let running = false
let last = 0
let drawn = 0
let alertTimer = 0
let width = 1
let height = 1

// the flight
const f = { t: 0, spd: 0, spdT: 0, spdUntil: 0, hit: 0, shake: 0, yaw: 0, yawT: 0, yawUntil: 0, yawV: 0, roll: 0, alt: 12400, wave: { ...FIRST_WAVE }, env: 0 }
const next = { accelerate: 0, impact: 0, yaw: 0 }

// ---------- the sky (v9) ----------

const NEBULA_FRAGMENT = `precision highp float;varying vec2 vUv;uniform float uT,uSpd,uHit,uRoll,uYaw,uSpin,uFlare;uniform vec2 uHitP,uRes,uSun;
float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+1.),f.x),f.y);}
float fbm(vec2 p){float s=0.,a=.5;for(int i=0;i<5;i++){s+=a*n(p);p=p*2.03+vec2(1.7,9.2);a*=.5;}return s;}
void main(){
  vec2 asp=vec2(uRes.x/uRes.y,1.),d=(vUv-.5)*asp,d0=d;
  float ang=uRoll-uSpin,cr=cos(ang),sr=sin(ang);d=mat2(cr,-sr,sr,cr)*d;d.x+=uYaw;
  float r=length(d),near=exp(-r*r*5.);
  vec2 hp=(vUv-uHitP)*asp;float hr=length(hp);d+=normalize(hp+1e-4)*sin(hr*40.-uT*12.)*.01*uHit*exp(-hr*2.5);
  float t=uT*.02;
  vec2 q=vec2(fbm(d*2.2+vec2(0,t)),fbm(d*2.2+vec2(5.2,1.3)-t));
  vec2 w=d*(1.-uSpd*.18*near)+near*(.06+uSpd*.10)*(q-.5);
  w+=vec2(uT*.0040,uT*.0016);
  vec3 col=vec3(0.);
  for(int s=0;s<4;s++){vec2 ws=w*(1.-float(s)*.03*uSpd*near);float f=fbm(ws*2.4+3.*vec2(fbm(ws*1.7+t*.5),fbm(ws*1.7+4.)));
    vec3 c=mix(vec3(.01,.03,.08),vec3(.05,.2,.42),smoothstep(.35,.85,f));c=mix(c,vec3(.3,.17,.52),smoothstep(.6,.95,fbm(ws*3.1+7.))*.5);
    c+=vec3(.25,.7,.95)*pow(smoothstep(.6,1.,f),3.)*.8;col+=c*.25;}
  col*=.75*(1.+uSpd*.3);col*=.6+.55*(1.-smoothstep(.3,1.3,r));
  vec2 sp=d0-uSun;float sd=length(sp),F=uFlare;
  col+=vec3(1.,.82,.55)*(1.1*exp(-sd*6.)+.5*exp(-sd*1.8))*F;
  col+=vec3(.55,.78,1.)*exp(-abs(sp.y)*90.)*exp(-abs(sp.x)*1.1)*.75*F;
  col+=vec3(1.,.7,.45)*smoothstep(.04,0.,abs(sd-.42))*.06*F;
  for(int i=0;i<5;i++){float g=.55-float(i)*.42;vec2 gp=uSun*g;float gr=.035+.03*float(i-(i/3)*3);
    float gd=length(d0-gp);vec3 tint=i==0?vec3(.5,.9,1.):i==1?vec3(.75,.55,1.):i==2?vec3(.4,1.,.7):i==3?vec3(1.,.6,.4):vec3(.5,.7,1.);
    col+=tint*(smoothstep(gr,gr*.6,gd)*.05+smoothstep(.006,0.,abs(gd-gr))*.06)*F;}
  col=mix(col,col*vec3(1.6,.55,.6)+vec3(.07,0,0),uHit*.6);gl_FragColor=vec4(col,1.);}`

function buildSky(canvas) {
  renderer = new THREE.WebGLRenderer({ canvas, antialias: false, powerPreference: 'low-power' })
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1) * 0.75)
  renderer.autoClear = false
  nebula = new THREE.ShaderMaterial({
    uniforms: {
      uT: { value: 0 }, uSpd: { value: 0 }, uHit: { value: 0 }, uHitP: { value: new THREE.Vector2(0.5, 0.5) }, uRes: { value: new THREE.Vector2(1, 1) },
      uRoll: { value: 0 }, uYaw: { value: 0 }, uSpin: { value: 0 }, uSun: { value: new THREE.Vector2(1, 0.4) }, uFlare: { value: 1 },
    },
    vertexShader: 'varying vec2 vUv;void main(){vUv=uv;gl_Position=vec4(position.xy,0.,1.);}',
    fragmentShader: NEBULA_FRAGMENT,
    depthWrite: false,
    depthTest: false,
  })
  bgScene = new THREE.Scene()
  bgCamera = new THREE.Camera()
  bgScene.add(new THREE.Mesh(new THREE.PlaneGeometry(2, 2), nebula))
  scene = new THREE.Scene()
  camera = new THREE.PerspectiveCamera(70, 1, 0.1, 2000)

  const starXyz = []
  for (let i = 0; i < 1600; i++) {
    const u = Math.random() * 2 - 1
    const a = Math.random() * Math.PI * 2
    const s = Math.sqrt(1 - u * u)
    starXyz.push(900 * s * Math.cos(a), 900 * s * Math.sin(a), 900 * u)
  }
  const starGeometry = new THREE.BufferGeometry()
  starGeometry.setAttribute('position', new THREE.Float32BufferAttribute(starXyz, 3))
  stars = new THREE.Points(starGeometry, new THREE.PointsMaterial({ color: 0xcfefff, size: 1.6, sizeAttenuation: false, transparent: true, opacity: 0.8 }))
  scene.add(stars)

  // dust: short streaks in a tube ahead of the ship (angle, radius, depth)
  dustPos = new Float32Array(DUST * 6)
  dustSeed = new Float32Array(DUST * 3)
  for (let i = 0; i < DUST; i++) {
    dustSeed[i * 3] = Math.random() * Math.PI * 2
    dustSeed[i * 3 + 1] = 3 + Math.random() * 60
    dustSeed[i * 3 + 2] = -Math.random() * 300
  }
  const dustGeometry = new THREE.BufferGeometry()
  dustGeometry.setAttribute('position', new THREE.BufferAttribute(dustPos, 3))
  dustLines = new THREE.LineSegments(dustGeometry, new THREE.LineBasicMaterial({ color: 0xaeeaff, transparent: true, opacity: 0.6, blending: THREE.AdditiveBlending, depthWrite: false }))
  dustLines.frustumCulled = false
  scene.add(dustLines)
}

function resize() {
  const el = box.value
  if (!el || !renderer) return
  width = el.clientWidth || 1280
  height = el.clientHeight || 720
  size.value = { w: width, h: height }
  const f = frameOf(width, height)
  const g = toScreen(quad(f.v, patch(f.v, layout(f.v).GAUGE)), f)
  // one card gap (22 px) under the gauges card, like the space between the cards
  const gaugeFoot = Math.max(g[2][1], g[3][1])
  alertTop.value = Math.round(gaugeFoot + 22 * f.k + ALERT_H / 2)
  renderer.setSize(width, height, false)
  camera.aspect = width / Math.max(1, height)
  camera.updateProjectionMatrix()
  nebula.uniforms.uRes.value.set(width, height)
  const dpr = Math.min(window.devicePixelRatio || 1, 2)
  hud.value.width = Math.round(width * dpr)
  hud.value.height = Math.round(height * dpr)
  if (!running) draw()
}

// ---------- events ----------

function accelerate() {
  if (heard()) sfx.whoosh()
  f.spdT = 1
  f.spdUntil = f.t + 2.6
}

function impact() {
  // never with less motion asked for: no red flash, no shake, no blinking alert
  if (calm.value) return
  if (heard()) sfx.impact()
  f.hit = 1
  f.shake = 1
  nebula.uniforms.uHitP.value.set(0.3 + Math.random() * 0.5, 0.3 + Math.random() * 0.4)
  hull.value = hullAfterHit(hull.value)
  // the cards glitch: two short pulses
  hitOn.value = false
  requestAnimationFrame(() => (hitOn.value = true))
  clearTimeout(hitTimer)
  hitTimer = setTimeout(() => (hitOn.value = false), 800)
  alert.value = false
  requestAnimationFrame(() => (alert.value = true))
  clearTimeout(alertTimer)
  alertTimer = setTimeout(() => (alert.value = false), 2400)
}

function scheduleFrom(t) {
  next.accelerate = t + nextGap('accelerate')
  next.impact = t + nextGap('impact')
  next.yaw = t + nextGap('yaw')
}

// ---------- one step of flight (v9's loop) ----------

function step(s) {
  f.t += s
  const t = f.t
  if (f.spdT && t > f.spdUntil) f.spdT = 0
  if (t > next.accelerate) {
    accelerate()
    next.accelerate = t + nextGap('accelerate')
  }
  if (t > next.impact) {
    if (!f.spdT) impact()
    next.impact = t + nextGap('impact')
  }
  if (t > next.yaw) {
    f.yawT = (Math.random() < 0.5 ? -1 : 1) * (1.5 + Math.random() * 3)
    f.yawUntil = t + 6
    next.yaw = t + nextGap('yaw')
  }
  if (f.yawT && t > f.yawUntil) f.yawT = 0

  f.spd += (f.spdT - f.spd) * Math.min(1, s * (f.spdT ? 1.6 : 1.1))
  f.hit = Math.max(0, f.hit - s / 1.3)
  f.shake = Math.max(0, f.shake - s / 0.7)
  const turn = steer({ yaw: f.yaw, rate: f.yawV }, f.yawT, s)
  f.yaw = turn.yaw
  f.yawV = turn.rate
  f.roll = THREE.MathUtils.degToRad(2.2 * Math.sin(t * 0.13) + 1 * Math.sin(t * 0.041) - f.yawV * 6)
  const wave = rollWave(f.wave, t)
  f.wave = wave.state
  f.env = wave.env
  f.alt += (3 + f.spd * 60) * s

  // spiral: dust swirls round the flight path, faster as it comes close; the tail curves back along the swirl
  const v = (26 + f.spd * 260) * s
  const len = 0.6 + f.spd * 14
  const om = (0.07 + f.env * 0.42 + f.spd * 0.3) * f.wave.dir
  for (let i = 0; i < DUST; i++) {
    let z = dustSeed[i * 3 + 2] + v
    if (z > -1) {
      z = -300
      dustSeed[i * 3] = Math.random() * Math.PI * 2
      dustSeed[i * 3 + 1] = 3 + Math.random() * 60
    }
    const near = 1 + (1 + z / 300) * 2.2
    const oi = om * near
    dustSeed[i * 3] += oi * s
    dustSeed[i * 3 + 2] = z
    const a = dustSeed[i * 3]
    const r = dustSeed[i * 3 + 1]
    const at = a - (oi * len) / (26 + f.spd * 260)
    const o = i * 6
    dustPos[o] = Math.cos(a) * r
    dustPos[o + 1] = Math.sin(a) * r
    dustPos[o + 2] = z
    dustPos[o + 3] = Math.cos(at) * r
    dustPos[o + 4] = Math.sin(at) * r
    dustPos[o + 5] = z - len
  }
  dustLines.geometry.attributes.position.needsUpdate = true
  // the ship rotating: far stars AND the nebula (and the sun) turn together
  stars.rotation.z += (0.004 + f.env * 0.06 + f.spd * 0.02) * f.wave.dir * s
}

// ---------- drawing ----------

function draw() {
  if (!renderer) return
  camera.rotation.set(0, THREE.MathUtils.degToRad(f.yaw), f.roll)
  const u = nebula.uniforms
  u.uT.value = f.t
  u.uSpd.value = f.spd
  u.uHit.value = f.hit
  u.uRoll.value = f.roll
  u.uSpin.value = stars.rotation.z
  u.uYaw.value = f.yaw * 0.01
  const [sx, sy] = sunOnScreen(f.roll - stars.rotation.z, f.yaw)
  u.uSun.value.set(sx, sy)
  u.uFlare.value = (0.92 + 0.08 * Math.sin(f.t * 0.7)) * (1 + f.spd * 0.35)
  zoomHud()
  renderer.clear()
  renderer.render(bgScene, bgCamera)
  renderer.render(scene, camera)
  // straight on the element, so the flight never makes Vue redraw anything
  if (tintEl.value) tintEl.value.style.opacity = (0.75 * Math.sin(Math.min(1, f.hit) * Math.PI * 0.5)).toFixed(3)
  drawHud(f.shake * f.shake)
}

// v9: while accelerating the HUD view widens by up to 4 degrees, so the cards pull back toward the
// centre; written as CSS variables on HOME (only when it changes), so Vue redraws nothing
const HUD_FOV = 46
let zoomWas = 1
let shakeWas = false
function zoomHud() {
  const home = box.value?.closest('.home')
  if (!home) return
  const z = Math.tan((HUD_FOV / 2) * (Math.PI / 180)) / Math.tan(((HUD_FOV + 4 * f.spd) / 2) * (Math.PI / 180))
  const rounded = Math.round(z * 10000) / 10000
  // the hit: the cards shake with the ship (v9: the HUD view jittered), on top of the zoom
  const sh = f.shake * f.shake
  if (sh > 0.0005 || shakeWas) {
    shakeWas = sh > 0.0005
    home.style.setProperty('--cockpit-sx', `${shakeWas ? ((Math.random() - 0.5) * 30 * sh).toFixed(1) : 0}px`)
    home.style.setProperty('--cockpit-sy', `${shakeWas ? ((Math.random() - 0.5) * 20 * sh).toFixed(1) : 0}px`)
  }
  if (rounded === zoomWas) return
  zoomWas = rounded
  home.style.setProperty('--cockpit-zoom', String(rounded))
  home.style.setProperty('--cockpit-cx', `${width / 2}px`)
  home.style.setProperty('--cockpit-cy', `${height / 2}px`)
}

// boresight, flight path marker, pitch ladder, bank arc and the speed and altitude tapes
function drawHud(sh) {
  const canvas = hud.value
  if (!canvas) return
  const g = canvas.getContext('2d')
  const dpr = canvas.width / Math.max(1, width)
  const w = width
  const h = height
  g.setTransform(dpr, 0, 0, dpr, 0, 0)
  g.clearRect(0, 0, w, h)
  const cx = w / 2 + (Math.random() - 0.5) * 10 * sh
  const cy = h / 2 + (Math.random() - 0.5) * 8 * sh
  const pd = Math.min(w, h) / 90
  const roll = f.roll
  g.strokeStyle = HUD_LINE
  g.fillStyle = HUD_LINE
  g.lineWidth = 1.4
  g.shadowColor = 'rgba(127, 230, 255, 0.7)'
  g.shadowBlur = 6
  g.font = `400 12px ${DIGITS}`
  g.textBaseline = 'middle'

  const lh = h * 0.13
  g.save()
  g.translate(cx, cy)
  g.rotate(-roll)
  g.beginPath()
  g.rect(-180, -lh, 360, lh * 2)
  g.clip()
  const pitch = Math.sin(f.t / 9) * 1.5
  for (let k = -15; k <= 15; k += 5) {
    const y = -(pitch - k) * pd * 2.2
    const len = k ? 52 : 150
    const gap = k ? 26 : 34
    g.setLineDash(k < 0 ? [6, 5] : [])
    g.beginPath()
    g.moveTo(-gap - len, y)
    g.lineTo(-gap, y)
    g.moveTo(gap, y)
    g.lineTo(gap + len, y)
    if (k) {
      const tick = k > 0 ? 7 : -7
      g.moveTo(-gap - len, y)
      g.lineTo(-gap - len, y + tick)
      g.moveTo(gap + len, y)
      g.lineTo(gap + len, y + tick)
    }
    g.stroke()
    if (k) {
      g.textAlign = 'right'
      g.fillText(Math.abs(k), -gap - len - 6, y)
      g.textAlign = 'left'
      g.fillText(Math.abs(k), gap + len + 6, y)
    }
  }
  g.setLineDash([])
  g.restore()

  g.beginPath()
  g.moveTo(cx - 22, cy)
  g.lineTo(cx - 11, cy)
  g.lineTo(cx - 5, cy + 7)
  g.lineTo(cx, cy)
  g.lineTo(cx + 5, cy + 7)
  g.lineTo(cx + 11, cy)
  g.lineTo(cx + 22, cy)
  g.stroke()

  const mx = cx + f.yaw * pd * 14
  const my = cy + pd * 3
  g.beginPath()
  g.arc(mx, my, 7, 0, Math.PI * 2)
  g.moveTo(mx - 7, my)
  g.lineTo(mx - 19, my)
  g.moveTo(mx + 7, my)
  g.lineTo(mx + 19, my)
  g.moveTo(mx, my - 7)
  g.lineTo(mx, my - 14)
  g.stroke()

  const br = Math.min(150, h * 0.22)
  g.beginPath()
  g.arc(cx, cy, br, Math.PI / 2 - 0.55, Math.PI / 2 + 0.55)
  g.stroke()
  for (const deg of [-30, -20, -10, 0, 10, 20, 30]) {
    const a = Math.PI / 2 + (deg * Math.PI) / 180
    const l = deg % 30 ? 6 : 11
    g.beginPath()
    g.moveTo(cx + Math.cos(a) * br, cy + Math.sin(a) * br)
    g.lineTo(cx + Math.cos(a) * (br + l), cy + Math.sin(a) * (br + l))
    g.stroke()
  }
  const pa = Math.PI / 2 - roll
  g.beginPath()
  g.moveTo(cx + Math.cos(pa) * (br - 2), cy + Math.sin(pa) * (br - 2))
  g.lineTo(cx + Math.cos(pa - 0.035) * (br - 12), cy + Math.sin(pa - 0.035) * (br - 12))
  g.lineTo(cx + Math.cos(pa + 0.035) * (br - 12), cy + Math.sin(pa + 0.035) * (br - 12))
  g.closePath()
  g.fill()

  const tape = (x, value, stepSize, label, left) => {
    const th = Math.min(210, h * 0.3)
    const tw = 54
    g.save()
    g.beginPath()
    g.rect(x - tw / 2, cy - th / 2, tw, th)
    g.clip()
    g.shadowBlur = 0
    g.lineWidth = 1
    for (let i = -6; i <= 6; i++) {
      const vv = Math.floor(value / stepSize) * stepSize + i * stepSize
      const y = cy - ((vv - value) / stepSize) * 22
      g.globalAlpha = 0.5 * Math.max(0, 1 - Math.abs(y - cy) / (th / 2)) ** 1.2
      g.beginPath()
      g.moveTo(left ? x + tw / 2 - 12 : x - tw / 2, y)
      g.lineTo(left ? x + tw / 2 : x - tw / 2 + 12, y)
      g.stroke()
      if (vv % (stepSize * 2) === 0) {
        g.textAlign = left ? 'right' : 'left'
        g.fillText(vv, left ? x + tw / 2 - 16 : x - tw / 2 + 16, y)
      }
    }
    g.restore()
    // no outer box: only the current reading is boxed and bright
    g.globalAlpha = 1
    g.lineWidth = 1.6
    g.shadowBlur = 8
    g.fillStyle = 'rgba(2, 12, 24, 0.9)'
    g.fillRect(x - tw / 2 - 6, cy - 11, tw + 12, 22)
    g.fillStyle = '#e8fbff'
    g.strokeRect(x - tw / 2 - 6, cy - 11, tw + 12, 22)
    g.textAlign = 'center'
    g.font = `400 14px ${DIGITS}`
    g.fillText(Math.round(value), x, cy + 1)
    g.fillStyle = HUD_LINE
    g.globalAlpha = 0.6
    g.shadowBlur = 0
    g.font = `700 9px ${LABELS}`
    g.fillText(label, x, cy - th / 2 - 10)
    g.globalAlpha = 1
    g.shadowBlur = 6
    g.lineWidth = 1.4
    g.font = `400 12px ${DIGITS}`
  }
  const off = Math.min(270, w * 0.19)
  tape(cx - off, 240 + f.spd * 760, 20, 'SPD', true)
  tape(cx + off, f.alt, 100, 'ALT', false)
}

// ---------- running and resting ----------

// 30 frames a second on any screen (60, 120 Hz): the next frame is due a fixed step after the last
// one was due, so frames stay evenly spaced instead of drifting into 33/50 ms pairs
function frame(now) {
  if (!running) return
  handle = requestAnimationFrame(frame)
  const gap = now - last
  if (gap < FRAME_MS - 4) return
  last = gap > FRAME_MS * 3 ? now : last + FRAME_MS * Math.max(1, Math.floor(gap / FRAME_MS))
  // the ship moves by the real time since the last drawn frame, so its speed never wobbles
  const real = now - drawn
  drawn = now
  step(Math.min(real, 100) / 1000)
  draw()
}

// with less motion asked for, a hit under way ends at once: the still frame shows no red, no shake
// and no alert
function settle() {
  f.hit = 0
  f.shake = 0
  clearTimeout(hitTimer)
  clearTimeout(alertTimer)
  hitOn.value = false
  alert.value = false
}

function sync() {
  if (calm.value) settle()
  const on = shouldRun({ enabled: props.enabled, visible: props.visible, awake: awake.value, focused: focused.value, calm: calm.value, lost: lost.value })
  if (on === running) {
    if (!running) draw()
    return
  }
  running = on
  cancelAnimationFrame(handle)
  if (running) {
    last = drawn = performance.now()
    handle = requestAnimationFrame(frame)
  } else draw()
}

const onVisibility = () => (awake.value = document.visibilityState === 'visible')
const onFocus = () => (focused.value = true)
const onBlur = () => (focused.value = false)
const onCalm = (e) => (calm.value = e.matches)

// ---------- a lost graphics context ----------

function disposeSky() {
  for (const s of [bgScene, scene]) {
    s?.traverse((o) => {
      o.geometry?.dispose?.()
      const mats = Array.isArray(o.material) ? o.material : o.material ? [o.material] : []
      for (const m of mats) m.dispose?.()
    })
  }
  renderer?.dispose()
}

// a GPU reset or sleep and resume: say we will handle it (preventDefault), so the card may give the
// context back, and rest until it does
function onContextLost(e) {
  e.preventDefault()
  lost.value = true
}

// back: the sky is built again on the same canvas, where the ship had got to (the flight, the turn of
// the stars, the place of the last hit), so it never stays black
function onContextRestored() {
  const spin = stars?.rotation.z ?? 0
  const hitAt = nebula?.uniforms.uHitP.value.clone()
  disposeSky()
  renderer = null
  try {
    buildSky(sky.value)
  } catch (error) {
    // the card gave back a context that cannot draw: handed to Vue (below), so ThemeScene's fence
    // takes the scene away and HOME shows the theme's still wallpaper
    skyError.value = error
    return
  }
  stars.rotation.z = spin
  if (hitAt) nebula.uniforms.uHitP.value.copy(hitAt)
  lost.value = false
  resize()
}

// a watcher's error reaches the parent's onErrorCaptured, which a canvas listener's never would
const skyError = ref(null)
watch(skyError, (error) => {
  if (error) throw error
})

watch(() => [props.enabled, props.visible, awake.value, focused.value, calm.value, lost.value], sync)

onMounted(() => {
  buildSky(sky.value)
  scheduleFrom(0)
  step(0)
  // resized on the next frame, never inside the observer's own pass
  let resizeFrame = 0
  observer = new ResizeObserver(() => {
    cancelAnimationFrame(resizeFrame)
    resizeFrame = requestAnimationFrame(resize)
  })
  observer.observe(box.value)
  resize()
  sky.value.addEventListener('webglcontextlost', onContextLost)
  sky.value.addEventListener('webglcontextrestored', onContextRestored)
  document.addEventListener('visibilitychange', onVisibility)
  window.addEventListener('focus', onFocus)
  window.addEventListener('blur', onBlur)
  calmQuery?.addEventListener?.('change', onCalm)
  focused.value = document.hasFocus()
  window.addEventListener('castle-music', onMusic)
  window.addEventListener('pointerdown', onPress)
  getSettings()
    .then((view) => sfx.setVolume(musicFrom(view.settings ?? view).volume))
    .catch(() => {})
  document.fonts?.load(`400 14px ${DIGITS}`).then(() => !running && draw()).catch(() => {})
  sync()
  draw()
})

onBeforeUnmount(() => {
  running = false
  cancelAnimationFrame(handle)
  clearTimeout(alertTimer)
  clearTimeout(hitTimer)
  observer?.disconnect()
  sky.value?.removeEventListener('webglcontextlost', onContextLost)
  sky.value?.removeEventListener('webglcontextrestored', onContextRestored)
  document.removeEventListener('visibilitychange', onVisibility)
  window.removeEventListener('focus', onFocus)
  window.removeEventListener('blur', onBlur)
  calmQuery?.removeEventListener?.('change', onCalm)
  window.removeEventListener('castle-music', onMusic)
  window.removeEventListener('pointerdown', onPress)
  sfx.close()
  const home = box.value?.closest('.home')
  for (const name of ['--cockpit-zoom', '--cockpit-cx', '--cockpit-cy', '--cockpit-sx', '--cockpit-sy']) home?.style.removeProperty(name)
  disposeSky()
  renderer?.forceContextLoss?.()
  renderer = null
})
</script>

<template>
  <!-- shown: only while HOME is the room in view (HOME stays in the page in every room, v-show), so
       the cockpit's look for pop-ups never reaches another room's sheets -->
  <div ref="box" class="cockpit" :class="{ shown: visible, hit: hitOn, 'chat-up': chatUp }" data-cockpit-scene>
    <canvas ref="sky" class="sky" aria-hidden="true"></canvas>
    <Cards v-model:chat-up="chatUp" :width="size.w" :height="size.h" :hit="hitOn" :visible="visible" :awake="awake" :focused="focused" />
    <canvas ref="hud" class="fly" aria-hidden="true"></canvas>
    <div ref="tintEl" class="tint" aria-hidden="true"></div>
    <div class="alert" :class="{ on: alert }" :style="{ top: `${alertTop}px` }" aria-hidden="true"><span class="tri">⚠</span>IMPACT DETECTED<small>HULL {{ hull }}%</small></div>
  </div>
</template>

<style>
@font-face {
  font-family: 'Cockpit Digits';
  src: url('./BitcountSingle-latin.woff2') format('woff2');
  font-weight: 400 600;
  font-display: swap;
}
</style>

<style scoped>
.cockpit {
  position: absolute;
  inset: 0;
  overflow: hidden;
  background: #020812;
}
.sky,
.fly {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  display: block;
}
/* an open side drawer (narrow window) covers the HUD lines on its side */
.fly {
  clip-path: inset(0 var(--cockpit-drawer-r, 0px) 0 var(--cockpit-drawer-l, 0px));
}
.tint {
  position: absolute;
  inset: 0;
  z-index: 30;
  opacity: 0;
  background: radial-gradient(ellipse at center, rgba(255, 40, 60, 0.05) 35%, rgba(255, 30, 50, 0.38) 100%);
}
.alert {
  position: absolute;
  z-index: 31;
  left: 50%;
  transform: translate(-50%, -50%);
  display: none;
  align-items: center;
  gap: 10px;
  box-sizing: border-box;
  height: 32px;
  padding: 0 16px;
  border: 1px solid #ff5d6c;
  background: rgba(40, 0, 8, 0.55);
  color: #ff7380;
  font: 700 12px/1.4 system-ui, -apple-system, 'Segoe UI', sans-serif;
  letter-spacing: 0.28em;
  white-space: nowrap;
}
.alert.on {
  display: flex;
  animation: cockpit-blink 0.5s steps(1) infinite;
}
.alert .tri {
  font-size: 18px;
  letter-spacing: 0;
}
.alert small {
  font: 400 11px 'Cockpit Digits', ui-monospace, monospace;
  letter-spacing: 0.08em;
  color: #ffb3ba;
}
@keyframes cockpit-blink {
  50% {
    opacity: 0.18;
  }
}
/* less motion asked for: nothing blinks (the scene also never raises the alert then) */
@media (prefers-reduced-motion: reduce) {
  .alert.on {
    animation: none;
  }
}
</style>
