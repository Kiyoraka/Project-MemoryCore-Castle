<script setup>
// HOME's MUSIC card, one row of the grid high in both its sizes. Wide: the cover in a ring of sound bars, the song's
// name, the wave, the slider, the sung line and the buttons. Narrow, half as wide: the cover, the name, the wave, the
// slider and the buttons. The wave only dances with the sound; the slider under it is what moves the song. The cover
// opens the albums and repeat. musicPlayer.js plays, so the song goes on in every room; the bars rest while HOME is
// hidden, and stand still for a member who asks for less motion.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { ensureThumbs, thumbUrls } from '../../composables/useThumbs.js'
import { clock } from '../../views/music/musicActions.js'
import MusicPanel from './MusicPanel.vue'
import SongSlider from './SongSlider.vue'
import { BANDS, PAST, WAVES, acrossOf, atRest, lively, loudOf, paintRing, paintWave, pastOf, smooth, waveCount } from './musicbars.js'
import { bars, fileUrl, hasNext, loadLibrary, next, pause, player, prev, toggle } from './musicPlayer.js'
import { seekShape } from './seekshapes.js'

const props = defineProps({
  // HOME is the room in view
  visible: { type: Boolean, default: true },
  theme: { type: Object, default: null },
  // the member has the MUSIC STUDIO room
  studio: { type: Boolean, default: true },
})
const emit = defineEmits(['studio'])
defineOptions({ inheritAttrs: false })

const FRAME_MS = 32 // thirty pictures a second are smooth here, and half the work
const PANEL = { width: 340, height: 420 } // MusicPanel's own size

const card = ref(null)
const cover = ref(null)
const ring = ref(null)
const wave = ref(null)
const panelAt = ref(null)

const shape = computed(() => seekShape(props.theme))
const empty = computed(() => player.read && !player.library.length && !player.take)
const coverSrc = computed(() => (player.cover ? thumbUrls.value[player.cover] ?? fileUrl(player.cover) : ''))
const name = computed(() => player.title || (player.read ? 'Choose a song' : player.error ? 'Music' : 'Reading your songs'))

const howTo = computed(() =>
  props.studio
    ? "Make one in MUSIC STUDIO, or put a song file in your memory's music folder."
    : "Put a song file in your memory's music folder, or add MUSIC STUDIO back in Settings > Rooms.",
)

// ---------- the bars ----------
const query = window.matchMedia?.('(prefers-reduced-motion: reduce)')
const calm = ref(query?.matches ?? false)
const awake = ref(document.visibilityState === 'visible')
const dancing = computed(() => player.playing && props.visible && awake.value && !calm.value)

let values = new Float32Array(BANDS)
let past = new Float32Array(PAST)
let peaks = null
let phase = 0
let raf = 0
let last = 0

function sized(canvas) {
  const [w, h] = [canvas.clientWidth, canvas.clientHeight]
  if (!w || !h) return null
  const dpr = Math.min(2, window.devicePixelRatio || 1)
  if (canvas.width !== Math.round(w * dpr)) canvas.width = Math.round(w * dpr)
  if (canvas.height !== Math.round(h * dpr)) canvas.height = Math.round(h * dpr)
  const ctx = canvas.getContext('2d')
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, w, h)
  // the canvas wears the theme's two colours in its own style, where the browser has worked them out
  const style = getComputedStyle(canvas)
  return { ctx, w, h, colours: { main: style.color, second: style.outlineColor } }
}

function paint() {
  const round = ring.value && sized(ring.value)
  if (round) paintRing(round.ctx, values, round.w, (cover.value?.offsetWidth ?? 0) / 2 + 2, round.colours)
  const wide = wave.value && sized(wave.value)
  if (wide) paintWave(wide.ctx, WAVES[shape.value], acrossOf(values, past, waveCount(wide.w)), wide.w, wide.h, phase, wide.colours)
}

function frame(now) {
  raf = requestAnimationFrame(frame)
  if (now - last < FRAME_MS) return
  phase += Math.min(0.1, (now - last) / 1000) * 2.4
  last = now
  const sound = lively(bars(BANDS), peaks)
  peaks = sound.peaks
  values = smooth(values, sound.values, BANDS)
  past = pastOf(past, loudOf(values))
  paint()
  // the song stopped: the bars sink to their rest, and then nothing is drawn any more
  if (!dancing.value && atRest(values) && atRest(past)) still()
}

function still() {
  cancelAnimationFrame(raf)
  raf = 0
}

function dance() {
  if (raf) return
  last = performance.now()
  raf = requestAnimationFrame(frame)
}

watch(dancing, (on) => {
  if (on) return dance()
  // a paused song's bars sink; hidden, or with less motion wanted, they rest at once
  if (raf && props.visible && awake.value && !calm.value) return
  still()
  values = new Float32Array(BANDS)
  past = new Float32Array(PAST)
  paint()
})
// at rest the card is drawn again when it looks different, and only then
watch([shape, () => props.theme, () => props.visible, empty, () => player.error], () => !raf && paint(), { flush: 'post' })

// ---------- the panel behind the cover ----------
function openPanel() {
  if (panelAt.value) return closePanel()
  const box = card.value.getBoundingClientRect()
  const below = box.bottom + 6
  panelAt.value = {
    left: Math.max(8, Math.min(box.left, window.innerWidth - PANEL.width - 8)),
    top: below + PANEL.height > window.innerHeight ? Math.max(8, box.top - PANEL.height - 6) : below,
  }
}
function closePanel() {
  panelAt.value = null
}
function leavePanel() {
  closePanel()
  cover.value?.focus()
}
function onDown(event) {
  if (panelAt.value && !event.target.closest?.('.music-panel, .music-card .cover')) closePanel()
}

watch(() => props.visible, (now) => {
  if (!now) return closePanel()
  // a member who had no songs may have made the first one in another room
  if (!player.library.length) loadLibrary(true)
})
watch(() => player.cover, (path) => path && ensureThumbs([path]), { immediate: true })

const onVisibility = () => (awake.value = document.visibilityState === 'visible')
const onCalm = () => (calm.value = query.matches)
let sizes
onMounted(() => {
  loadLibrary()
  sizes = new ResizeObserver(() => !raf && paint())
  sizes.observe(card.value)
  document.addEventListener('visibilitychange', onVisibility)
  window.addEventListener('pointerdown', onDown, true)
  query?.addEventListener?.('change', onCalm)
  // switched on again while a song goes on somewhere
  if (dancing.value) dance()
})
onBeforeUnmount(() => {
  still()
  // the card is switched off: a song nobody could stop any more stops with it
  pause()
  sizes?.disconnect()
  document.removeEventListener('visibilitychange', onVisibility)
  window.removeEventListener('pointerdown', onDown, true)
  query?.removeEventListener?.('change', onCalm)
})
</script>

<template>
  <!-- the buttons are "link" ones: a theme's scene leaves those as they are instead of dressing them as switches -->
  <section ref="card" class="widget music-card" aria-label="Music">
    <div v-if="empty" class="none">
      <p>No songs yet. {{ howTo }}</p>
      <button v-if="studio" type="button" @click="emit('studio')">Open MUSIC STUDIO</button>
    </div>
    <div v-else class="now">
      <div class="disc">
        <canvas ref="ring" aria-hidden="true"></canvas>
        <button ref="cover" type="button" class="cover link" aria-label="Albums and repeat" title="Albums and repeat" aria-haspopup="dialog" :aria-expanded="!!panelAt" @click="openPanel" @keydown.esc="closePanel">
          <img v-if="coverSrc" :src="coverSrc" alt="" draggable="false" />
          <span v-else aria-hidden="true">&#9835;</span>
        </button>
      </div>
      <div class="song">
        <div class="names">
          <strong :title="name">{{ name }}</strong>
          <span class="album">{{ player.subtitle }}</span>
          <span v-if="player.duration" class="time">{{ clock(player.time) }} / {{ clock(player.duration) }}</span>
        </div>
        <p v-if="player.error" class="problem" role="alert" :title="player.error">{{ player.error }}</p>
        <canvas v-else ref="wave" class="wave" aria-hidden="true"></canvas>
        <SongSlider :shape="shape" />
        <p class="lyric">{{ player.lyric }}</p>
      </div>
      <div class="buttons">
        <button type="button" class="link" aria-label="Previous song" title="Previous song" :disabled="!player.take" @click="prev">
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6h2.2v12H6zM19 6v12l-9.2-6z" /></svg>
        </button>
        <button type="button" class="link main" :aria-label="player.playing ? 'Pause' : 'Play'" :title="player.playing ? 'Pause' : 'Play'" @click="toggle">
          <svg v-if="player.playing" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 5h3.6v14H7zM13.4 5H17v14h-3.6z" /></svg>
          <svg v-else viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5v14l11-7z" /></svg>
        </button>
        <button type="button" class="link" aria-label="Next song" title="Next song" :disabled="!hasNext()" @click="next">
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15.8 6H18v12h-2.2zM5 6v12l9.2-6z" /></svg>
        </button>
      </div>
    </div>
    <MusicPanel v-if="panelAt" :place="panelAt" @close="leavePanel" />
  </section>
</template>

<style scoped>
/* One row stays one row in every theme, so the text of a theme that draws its cards larger is not enlarged here. */
.music-card {
  --content-scale: 1;
  container-type: inline-size;
  display: grid;
  align-items: center;
  padding: 7px 10px;
  overflow: hidden !important; /* it always fits its row; a skin's ripples under a card never make it scroll */
}

.now {
  position: relative;
  z-index: 1; /* over what a skin draws at a card's foot */
  --disc: 88px;
  display: grid;
  grid-template-columns: var(--disc) minmax(0, 1fr);
  grid-template-rows: auto auto;
  column-gap: 10px;
  align-items: center;
}

.disc {
  position: relative;
  display: grid;
  grid-row: 1 / 3;
  place-items: center;
  width: var(--disc);
  height: var(--disc);
}

canvas {
  color: var(--accent);
  /* never drawn: paint() reads the second colour here */
  outline-color: color-mix(in srgb, var(--accent) 60%, var(--text));
}

.disc canvas {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  pointer-events: none;
}

.cover {
  position: relative;
  display: grid;
  place-items: center;
  width: calc(var(--disc) - 28px);
  height: calc(var(--disc) - 28px);
  padding: 0;
  border: 0;
  border-radius: 50%;
  background: none;
  color: var(--accent);
  font-size: 22px;
  cursor: pointer;
}

.cover img,
.cover span {
  display: grid;
  place-items: center;
  width: 100%;
  height: 100%;
  border-radius: 50%;
  object-fit: cover;
}

.cover span {
  background: color-mix(in srgb, var(--accent) 16%, transparent);
}

.cover:hover img,
.cover:hover span {
  box-shadow: 0 0 0 2px var(--accent);
}

.song {
  min-width: 0;
}

.names {
  display: flex;
  gap: 8px;
  align-items: baseline;
  padding-right: 20px; /* the close button in the card's corner (App.vue) */
  line-height: 18px;
  white-space: nowrap;
}

.names strong {
  overflow: hidden;
  text-overflow: ellipsis;
  font-size: 14px;
  font-weight: 600;
}

.album,
.time,
.lyric {
  display: none;
  font-size: 12px;
  color: var(--text-dim);
}

.wave {
  display: block;
  width: 100%;
  height: 20px;
}

.problem {
  overflow: hidden;
  margin: 0;
  font-size: 12px;
  line-height: 20px;
  white-space: nowrap;
  text-overflow: ellipsis;
  color: var(--warn);
}

.buttons {
  display: flex;
  gap: 8px;
  align-items: center;
  justify-content: center;
}

.buttons button {
  display: grid;
  place-items: center;
  width: 24px;
  height: 24px;
  padding: 0;
  border: 0;
  border-radius: 50%;
  background: none;
  color: var(--text);
  cursor: pointer;
}

.buttons svg {
  width: 18px;
  height: 18px;
  fill: currentColor;
}

.buttons button:hover:not(:disabled) {
  color: var(--accent);
}

.buttons button:disabled {
  opacity: 0.4;
  cursor: default;
}

button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.none {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 14px;
  align-items: center;
  padding-right: 20px;
}

.none p {
  flex: 1 1 200px;
  margin: 0;
  font-size: 12px;
  line-height: 1.35;
  color: var(--text-dim);
}

.none button {
  padding: 5px 10px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--accent) 12%, transparent);
  color: var(--text);
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}

/* the wide card */
@container (min-width: 456px) {
  .now {
    --disc: 94px;
    grid-template-columns: var(--disc) minmax(0, 1fr) auto;
    grid-template-rows: auto;
    column-gap: 14px;
  }

  .disc {
    grid-row: 1;
  }

  .names {
    padding-right: 0;
  }

  .album,
  .time,
  .lyric {
    display: block;
  }

  .album {
    overflow: hidden;
    flex: 1 1 0;
    text-overflow: ellipsis;
  }

  .time {
    flex: none;
    font-variant-numeric: tabular-nums;
  }

  .wave {
    height: 24px;
  }

  .problem {
    line-height: 24px;
  }

  .lyric {
    overflow: hidden;
    height: 16px;
    margin: 0;
    line-height: 16px;
    font-style: italic;
    white-space: nowrap;
    text-overflow: ellipsis;
    color: color-mix(in srgb, var(--accent) 50%, var(--text));
  }

  .buttons {
    padding-right: 6px;
  }

  .buttons .main {
    width: 42px;
    height: 42px;
    border: 1px solid currentColor;
  }

  .buttons .main svg {
    width: 22px;
    height: 22px;
  }
}
</style>
