<script setup>
// A theme's own scene (theme.json "scene": true, themes/scenes.js), mounted on HOME like ThemeVideo.
// Fenced: if the scene cannot load or fails while running, it is taken away, any widget places it set
// are dropped, and HOME shows the theme's still wallpaper with the member's widgets, as for any theme.
import { defineAsyncComponent, onBeforeUnmount, onErrorCaptured, ref, shallowRef, watch } from 'vue'
import { sceneLoader, scenePlacer } from '../themes/scenes.js'

const props = defineProps({
  theme: { type: Object, default: null },
  visible: { type: Boolean, default: true },
  enabled: { type: Boolean, default: false },
  sound: { type: Boolean, default: false },
})
const emit = defineEmits(['failed'])

const scene = shallowRef(null)
const failed = ref(false)

function stop(error) {
  failed.value = true
  scenePlacer.value = null
  console.warn('[castle] theme scene stopped:', error)
  emit('failed', `${props.theme?.name ?? 'This theme'}'s scene could not run, so HOME shows its still picture.`)
}

// Castle builds a fresh theme object whenever settings load or save; the scene starts again only
// when the theme itself changes, so flipping a setting never restarts it
watch(
  () => (props.theme ? `${props.theme.source}/${props.theme.id}` : ''),
  () => {
    failed.value = false
    scenePlacer.value = null
    const loader = sceneLoader(props.theme)
    scene.value = loader ? defineAsyncComponent({ loader, onError: (error, _retry, fail) => { fail(); stop(error) } }) : null
  },
  { immediate: true },
)

onErrorCaptured((error) => {
  stop(error)
  return false
})
onBeforeUnmount(() => (scenePlacer.value = null))
</script>

<template>
  <div v-if="scene && !failed" class="theme-scene">
    <component :is="scene" :theme="theme" :visible="visible" :enabled="enabled" :sound="sound" />
  </div>
</template>

<style scoped>
.theme-scene {
  position: absolute;
  inset: 0;
  pointer-events: none;
}
</style>
