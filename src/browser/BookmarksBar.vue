<script setup>
// BROWSER's bookmarks bar and its folder list, out of BrowserWindow.vue: the bar's folders and sites,
// Bring my Chrome bookmarks while there are none, and deleting for good (the Keep's bookmark-delete-2):
// an x on a site on hover or focus, a trash on every row of an open folder, and the folder's own
// trash, which asks inline before the whole folder goes. A deleted bookmark is on the gone list
// (vault.rs), so a Chrome import never brings it back.
import { computed, ref, watch } from 'vue'
import { bookmarksBringChrome, bookmarksRemove } from '../api/castle.js'
import { barOf, folderAsk, folderUrls } from './browserview.js'

const props = defineProps({
  // every bookmark, as bookmarksAll gives them
  marks: { type: Array, default: () => [] },
})
// open: a bookmark pressed; changed: the bookmarks changed (read them again); overlay: the folder
// list is up (the pages step aside); problem: one line for the window
const emit = defineEmits(['open', 'changed', 'overlay', 'problem'])

const bar = computed(() => barOf(props.marks))
const openFolder = ref('')
const folderShown = computed(() => bar.value.folders.find((f) => f.name === openFolder.value) ?? null)
const asking = ref(false)
const chromeProfiles = ref([])
// a folder emptied by deletes closes itself, and its question with it
watch(folderShown, (f) => {
  emit('overlay', Boolean(f))
  if (!f) {
    openFolder.value = ''
    asking.value = false
  }
})

function toggleFolder(name) {
  openFolder.value = openFolder.value === name ? '' : name
  asking.value = false
}

function open(url) {
  openFolder.value = ''
  emit('open', url)
}

async function act(work) {
  emit('problem', '')
  try {
    await work()
  } catch (reason) {
    emit('problem', String(reason))
  }
}

const remove = (urls) =>
  act(async () => {
    await bookmarksRemove(urls)
    emit('changed')
  })

const removeFolder = () =>
  act(async () => {
    await bookmarksRemove(folderUrls(bar.value, openFolder.value))
    asking.value = false
    emit('changed')
  })

const bringChrome = (profile = null) =>
  act(async () => {
    const done = await bookmarksBringChrome(profile)
    chromeProfiles.value = done.profiles ?? []
    if (!chromeProfiles.value.length) emit('changed')
  })
</script>

<template>
  <nav class="marks" aria-label="Bookmarks">
    <template v-if="marks.length">
      <button v-for="f in bar.folders" :key="f.name" class="mark folder" :class="{ open: openFolder === f.name }" @click="toggleFolder(f.name)">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="#f5c864" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /></svg>
        {{ f.name }}
      </button>
      <span v-if="bar.folders.length && bar.sites.length" class="rule" aria-hidden="true"></span>
      <span v-for="s in bar.sites" :key="s.url" class="mark-site">
        <button class="mark" :title="s.url" @click="open(s.url)">{{ s.title }}</button>
        <button class="mark-x" :aria-label="`Delete the bookmark ${s.title}`" title="Delete this bookmark" @click="remove([s.url])">×</button>
      </span>
    </template>
    <template v-else>
      <button v-if="!chromeProfiles.length" class="mark" @click="bringChrome()">★ Bring my Chrome bookmarks</button>
      <template v-else>
        <span class="mark-say">Which Chrome profile?</span>
        <button v-for="p in chromeProfiles" :key="p.folder" class="mark" @click="bringChrome(p.folder)">{{ p.name }}</button>
      </template>
    </template>
  </nav>
  <div v-if="folderShown" class="folder-list" role="menu" :aria-label="folderShown.name">
    <div class="folder-head">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="#f5c864" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /></svg>
      <template v-if="!asking">
        <span class="folder-name">{{ folderShown.name }}</span>
        <button class="mark-trash" :aria-label="`Delete the folder ${folderShown.name}`" title="Delete this folder and its bookmarks" @click="asking = true">🗑</button>
      </template>
      <template v-else>
        <span class="ask">{{ folderAsk(folderShown.name, folderShown.items.length) }}</span>
        <button class="mark ask-delete" @click="removeFolder">Delete</button>
        <button class="mark" @click="asking = false">Keep</button>
      </template>
    </div>
    <span v-for="i in folderShown.items" :key="i.url" class="folder-row">
      <button class="mark" role="menuitem" :title="i.url" @click="open(i.url)">
        {{ i.title }}<small v-if="i.sub"> {{ i.sub }}</small>
      </button>
      <button class="mark-x" :aria-label="`Delete the bookmark ${i.title}`" title="Delete this bookmark" @click="remove([i.url])">×</button>
    </span>
    <button class="mark close" @click="openFolder = ''">Close</button>
  </div>
</template>

<style scoped>
.marks,
.folder-list {
  flex-shrink: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  padding: 0 12px 8px;
}
.folder-list {
  max-height: 40vh;
  overflow-y: auto;
}
.mark {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  max-width: 220px;
  padding: 4px 10px;
  border-radius: 9px;
  border: 1px solid var(--line);
  background: color-mix(in srgb, var(--background) 45%, transparent);
  color: var(--text);
  font-size: 12.5px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  cursor: pointer;
}
.mark small {
  color: var(--text-dim);
}
.mark.open {
  border-color: #f5c864;
}
.mark-say {
  font-size: 12.5px;
  color: var(--text-dim);
}
.rule {
  width: 1px;
  height: 18px;
  background: var(--line);
}
/* a site or a row with its x: the x shows on hover or focus, and the pill makes room for it */
.mark-site,
.folder-row {
  display: inline-flex;
  align-items: center;
  gap: 2px;
}
.mark-x,
.mark-trash {
  width: 0;
  padding: 0;
  overflow: hidden;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: var(--text-dim);
  font-size: 14px;
  line-height: 1;
  cursor: pointer;
  opacity: 0;
  transition: width 0.12s ease, opacity 0.12s ease;
}
.mark-site:hover .mark-x,
.mark-site:focus-within .mark-x,
.folder-row:hover .mark-x,
.folder-row:focus-within .mark-x,
.folder-head .mark-trash {
  width: 22px;
  height: 22px;
  opacity: 1;
}
.mark-x:hover,
.mark-trash:hover {
  color: var(--text);
  background: color-mix(in srgb, var(--accent, #f5c864) 22%, transparent);
}
.folder-head {
  flex-basis: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 2px 2px 4px;
  font-size: 12.5px;
  color: var(--text);
}
.folder-name {
  font-weight: 600;
}
.ask {
  color: var(--text);
}
.mark.ask-delete {
  border-color: color-mix(in srgb, var(--accent, #f5c864) 70%, transparent);
}
</style>
