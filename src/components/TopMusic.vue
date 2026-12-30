<script setup>
// Castle's sound, in the top bar beside Settings and there for every member: the speaker silences the
// whole Castle (every window, voice, room and alert, sound.js) and gives it back as it was; the slider is
// how loud Castle's own sounds are. Beside them stays WORLD's own music switch: it saves only the music
// (never the rest of the settings) and tells the player at once, so a flip is heard immediately. It reads
// the saved choice again every few seconds, like the player does, so it never shows an old state. The
// music plays by it whether or not the WORLD room is shown.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { getSettings, worldMusic } from '../api/castle.js'
import { isMac, shortcutLabel } from '../platform.js'
import { musicFrom, wheelVolume } from './music.js'
import { setSilent, setVolume, sound } from './sound.js'
import { SOUND_KEYS, isSoundKey } from './soundkeys.js'

const POLL_MS = 4000
const PROBLEM_MS = 6000
const ready = ref(false)
const on = ref(false)
const problem = ref('')
let timer = 0
let problemOver = 0
let liveUntil = 0 // just changed here: the saved copy may still be old

const title = computed(() => (on.value ? 'Music on: click to turn it off' : 'Music off: click to turn it on'))
const keys = shortcutLabel(SOUND_KEYS)
const speakerTitle = computed(() => (sound.silent ? `Castle is silent. Click for sound (${keys})` : `Silence all of Castle (${keys})`))

async function read() {
  try {
    const saved = musicFrom((await getSettings()).settings)
    if (Date.now() > liveUntil) on.value = saved.music
    ready.value = true
  } catch {
    // outside Castle: no music switch
  }
}

async function flip() {
  on.value = !on.value
  window.dispatchEvent(new CustomEvent('castle-music', { detail: { music: on.value } }))
  liveUntil = Date.now() + 5000
  try {
    await worldMusic({ music: on.value })
  } catch {
    // not saved: show what is really saved again
    liveUntil = 0
    read()
  }
}

// a choice that could not be saved is in force all the same; why it was not kept shows for a moment
function say(words) {
  if (!words) return
  problem.value = words
  clearTimeout(problemOver)
  problemOver = setTimeout(() => (problem.value = ''), PROBLEM_MS)
}
const hush = async () => say(await setSilent(!sound.silent))
const slide = async (event) => say(await setVolume(event.target.value))
// The mouse wheel over the sound controls: up is louder, down is quieter. The sound follows at once.
async function wheel(event) {
  const next = wheelVolume(sound.volume, event.deltaY)
  if (next !== sound.volume) say(await setVolume(next))
}
function onKey(event) {
  if (!isSoundKey(event, isMac)) return
  event.preventDefault()
  hush()
}

onMounted(async () => {
  window.addEventListener('keydown', onKey)
  timer = setInterval(read, POLL_MS)
  await read()
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  clearInterval(timer)
  clearTimeout(problemOver)
})
</script>

<template>
  <div class="top-music" :class="{ on }" title="Scroll the mouse wheel here to change the volume" @wheel.prevent="wheel">
    <template v-if="ready">
      <span class="note" aria-hidden="true">&#9835;</span>
      <button class="flip" :class="{ on }" role="switch" :aria-checked="on" aria-label="Music" :title="title" @click="flip">
        <span class="knob"></span>
      </button>
    </template>
    <button class="speaker" :class="{ silent: sound.silent }" :aria-pressed="sound.silent" aria-label="Silence all of Castle" :title="speakerTitle" @click="hush">
      <svg width="17" height="17" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 6v4h2.5L8 13V3L4.5 6z" /><path v-if="sound.silent" d="M1.5 14.5l13-13" /><path v-else d="M10.5 5.8a3 3 0 0 1 0 4.4M12.4 3.8a6 6 0 0 1 0 8.4" /></svg>
    </button>
    <input type="range" :class="{ silent: sound.silent }" min="0" max="1" step="0.05" :value="sound.volume" aria-label="Castle's volume" title="Castle's volume" @input="slide" />
    <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
  </div>
</template>

<style scoped>
.top-music {
  position: relative;
  display: flex;
  align-items: center;
  gap: 8px;
  margin-right: 8px;
  color: var(--text-dim);
}
.top-music.on .note {
  color: var(--accent);
}
.note {
  font-size: 15px;
}
.flip {
  position: relative;
  flex: none;
  width: 40px;
  height: 22px;
  padding: 0;
  border-radius: 11px;
  border: 1px solid var(--line, rgba(255, 255, 255, 0.2));
  background: rgba(255, 255, 255, 0.12);
  cursor: pointer;
  transition: background 0.2s ease;
}
.flip .knob {
  position: absolute;
  top: 2px;
  left: 2px;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: #fff;
  transition: transform 0.2s ease;
}
.flip.on {
  background: var(--accent, #9b7dff);
}
.flip.on .knob {
  transform: translateX(18px);
}
.speaker {
  display: grid;
  flex: none;
  place-items: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: none;
  color: var(--text-dim);
  cursor: pointer;
}
.speaker:hover {
  color: var(--text);
  background: var(--hover);
}
.speaker.silent {
  color: var(--accent);
}
.problem {
  position: absolute;
  top: calc(100% + 6px);
  right: 0;
  z-index: 50;
  width: 230px;
  margin: 0;
  padding: 8px 10px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--panel-background);
  -webkit-backdrop-filter: blur(var(--glass-blur, 12px));
  backdrop-filter: blur(var(--glass-blur, 12px));
  color: var(--text);
  font-size: 12px;
}
input[type='range'].silent {
  opacity: 0.45;
}
input[type='range'] {
  width: 84px;
  accent-color: var(--accent, #9b7dff);
}
.flip:focus-visible,
.speaker:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
</style>
