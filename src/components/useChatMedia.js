// Chat's pictures, films and the companion's voice: each shown straight from its file, once the core
// lets that one file onto the asset protocol (only files the chat showed, or pictures the member
// shared), their lengths, and one player that plays one voice at a time and never cuts one off.
// Nothing is held in the page as a data URL: a long day of pictures that way froze the Keep.
import { reactive, ref } from 'vue'
import { convertFileSrc } from '@tauri-apps/api/core'
import { chatMedia, chatMediaStream } from '../api/castle.js'
import { follow } from './sound.js'
import { createVoiceQueue, gapAfter } from './voicequeue.js'

export function useChatMedia(room) {
  // path -> file link (null when it cannot be shown)
  const media = reactive({})
  const durations = reactive({})
  const playing = ref(null)
  const player = new Audio()
  follow(player)
  // a voice that lands while another plays waits its turn
  const voices = createVoiceQueue()
  const isPlaying = () => !!playing.value && !player.paused && !player.ended
  // the breath before the next line; the member's click or a stop ends it
  let breath
  let said = ''

  player.addEventListener('ended', () => {
    playing.value = null
    const next = voices.ended()
    if (next) breath = setTimeout(() => startVoice(next), gapAfter(said))
  })

  // The core allows that one file, and the page reads it from disk as it needs it.
  async function streamOf(path) {
    await chatMediaStream(path, room())
    return convertFileSrc(path)
  }

  async function loadMedia(entry) {
    if (!entry.path || media[entry.path]) return media[entry.path]
    try {
      media[entry.path] = await streamOf(entry.path)
      if (entry.role === 'voice') {
        const probe = new Audio(media[entry.path])
        probe.addEventListener('loadedmetadata', () => (durations[entry.path] = probe.duration))
      }
    } catch {
      media[entry.path] = null
    }
    return media[entry.path]
  }

  const loadPath = (path) => loadMedia({ path, role: 'picture' })

  // The picture's own pixels as a data URL, for the one place that draws it on a canvas (the markup
  // sheet: a file link would taint the canvas). Asked when needed, never kept here.
  const pixelsOf = (path) => chatMedia(path, room())

  async function startVoice(entry) {
    clearTimeout(breath)
    const url = await loadMedia(entry)
    if (!url) {
      const next = voices.ended()
      if (next) startVoice(next)
      return
    }
    player.pause()
    player.src = url
    player.currentTime = 0
    try {
      await player.play()
      playing.value = entry.path
      said = entry.text ?? ''
    } catch {
      playing.value = null
      voices.stop() // the page may not play by itself now: nothing waits behind a line that cannot start
    }
  }

  // the member's click: this voice plays now and the waiting line is cleared
  const playVoice = (entry) => startVoice(voices.choose(entry))

  function toggleVoice(entry) {
    if (playing.value === entry.path) {
      player.pause()
      voices.stop()
      playing.value = null
    } else {
      playVoice(entry)
    }
  }

  // A voice that arrived live plays now, or waits its turn behind the one playing.
  function arrive(entry) {
    const now = voices.arrive(entry, isPlaying())
    if (now) startVoice(now)
  }

  function stop() {
    clearTimeout(breath)
    voices.stop()
    player.pause()
  }

  return { media, durations, playing, loadMedia, loadPath, pixelsOf, playVoice, toggleVoice, arrive, stop }
}
