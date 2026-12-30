<script setup>
// The MUSIC card's small panel, opened by its cover: the member's albums, an album's songs, and repeat. With a second
// source of songs its switch stands at the top by itself (SOURCES), and that source's shelf takes the shelf's place.
import { computed, onMounted, ref, watch } from 'vue'
import { ensureThumbs, thumbUrls } from '../../composables/useThumbs.js'
import { cycleRepeat, fileUrl, loadLibrary, play, player, SOURCES } from './musicPlayer.js'
import { REPEAT_WORDS } from './shelf.js'

defineProps({
  // where the card asks it to stand: { top, left } in px
  place: { type: Object, required: true },
})
defineEmits(['close'])

const root = ref(null)
// the album whose songs are shown; the one playing is open to begin with
const open = ref(player.album?.folder ?? '')
const album = computed(() => player.library.find((a) => a.folder === open.value) ?? null)
const isOn = (index) => player.album?.folder === open.value && player.trackIndex === index
const songs = (n) => `${n} ${n === 1 ? 'song' : 'songs'}`
// the small copy of a cover; the cover itself until there is one
const coverOf = (path) => thumbUrls.value[path] ?? fileUrl(path)

watch(() => player.library, (all) => ensureThumbs(all.map((a) => a.cover)), { immediate: true })
onMounted(() => {
  // a song made a moment ago shows at once
  loadLibrary(true)
  root.value?.querySelector('button')?.focus({ preventScroll: true })
})
</script>

<template>
  <Teleport to="body">
    <div ref="root" class="music-panel" role="dialog" aria-label="Music" :style="{ top: `${place.top}px`, left: `${place.left}px` }" @keydown.esc.stop="$emit('close')">
      <header>
        <button v-if="album" type="button" class="small" @click="open = ''">Back to albums</button>
        <span v-else class="panel-head">{{ SOURCES.length > 1 ? 'MUSIC' : SOURCES[0].name }}</span>
        <button type="button" class="small" :class="{ on: player.repeat !== 'off' }" title="Press to change it" @click="cycleRepeat">{{ REPEAT_WORDS[player.repeat] }}</button>
      </header>
      <div v-if="SOURCES.length > 1" class="sources" role="group" aria-label="Where the songs come from">
        <button v-for="s in SOURCES" :key="s.id" type="button" class="small" :class="{ on: player.source === s.id }" :aria-pressed="player.source === s.id" @click="player.source = s.id">{{ s.name }}</button>
      </div>

      <template v-if="album">
        <strong class="album-name">{{ album.title }}</strong>
        <ol class="songs">
          <li v-for="(song, i) in album.tracks" :key="`${i}-${song.slug}`">
            <button type="button" :class="{ on: isOn(i) }" :aria-current="isOn(i) ? 'true' : undefined" @click="play(album.folder, i)">
              <span class="number">{{ i + 1 }}</span><span class="name">{{ song.title }}</span>
            </button>
          </li>
        </ol>
      </template>
      <div v-else-if="player.library.length" class="albums">
        <button v-for="a in player.library" :key="a.folder" type="button" :class="{ on: a.folder === player.album?.folder }" @click="open = a.folder">
          <img v-if="a.cover" :src="coverOf(a.cover)" alt="" draggable="false" />
          <span v-else class="plain" aria-hidden="true">&#9835;</span>
          <span class="name">{{ a.title }}</span>
          <small>{{ songs(a.tracks.length) }}</small>
        </button>
      </div>
      <p v-else class="quiet">{{ player.read ? 'No songs yet.' : 'Reading your songs.' }}</p>
      <p v-if="player.error" class="problem" role="alert">{{ player.error }}</p>
    </div>
  </Teleport>
</template>

<style scoped>
.music-panel {
  position: fixed;
  z-index: 60;
  display: flex;
  flex-direction: column;
  gap: 10px;
  box-sizing: border-box; /* the card places it by this width and height */
  width: 340px;
  max-height: min(420px, calc(100vh - 16px));
  overflow: auto;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 12px;
  background: var(--background);
  color: var(--text);
  box-shadow: 0 12px 36px rgba(0, 0, 0, 0.45);
  font-size: 12px;
  scrollbar-width: var(--scrollbar-width);
  scrollbar-color: var(--scrollbar-thumb) var(--scrollbar-track);
}

header,
.sources {
  display: flex;
  flex: none;
  gap: 8px;
  align-items: center;
  justify-content: space-between;
}

.panel-head {
  font-size: 10px;
  letter-spacing: 0.16em;
  color: var(--text-dim);
}

button {
  color: var(--text);
  font: inherit;
  cursor: pointer;
}

.small {
  padding: 5px 9px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: color-mix(in srgb, var(--accent) 10%, transparent);
}

.sources .small {
  flex: 1;
}

.small.on {
  border-color: var(--accent);
}

.album-name {
  flex: none;
  font-weight: 500;
  font-size: 14px;
}

.albums {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}

.albums button {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
  padding: 4px;
  border: 1px solid transparent;
  border-radius: 10px;
  background: none;
  text-align: left;
}

.albums img,
.plain {
  display: grid;
  place-items: center;
  width: 100%;
  aspect-ratio: 1;
  border-radius: 8px;
  object-fit: cover;
  background: color-mix(in srgb, var(--accent) 16%, transparent);
  color: var(--accent);
  font-size: 26px;
}

.name {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

small,
.number,
.quiet {
  color: var(--text-dim);
}

.songs {
  margin: 0;
  padding: 0;
  list-style: none;
}

.songs button {
  display: flex;
  gap: 10px;
  width: 100%;
  padding: 7px 8px;
  border: 1px solid transparent;
  border-radius: 8px;
  background: none;
  text-align: left;
}

.number {
  flex: none;
  min-width: 1.4em;
  text-align: right;
  font-variant-numeric: tabular-nums;
}

.albums button:hover,
.songs button:hover,
.small:hover {
  background: color-mix(in srgb, var(--accent) 22%, transparent);
}

.albums button.on,
.songs button.on {
  border-color: var(--accent);
}

button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}

.quiet,
.problem {
  margin: 0;
  line-height: 1.45;
}

.problem {
  color: var(--warn);
}
</style>
