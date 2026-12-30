<script setup>
// The one Dreams page of the window, opened from HOME's DREAMS card or from Settings, and the watch
// that lets the companion dream once a night. Its state is useDreams'.
import { onBeforeUnmount, onMounted } from 'vue'
import DreamsPage from './DreamsPage.vue'
import { useDreams } from './useDreams.js'

defineProps({ companion: { type: String, default: 'your companion' } })
const { page, closePage, nightTick } = useDreams()
let timer
onMounted(() => (timer = setInterval(nightTick, 60 * 1000)))
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <DreamsPage v-if="page" :companion="companion" @close="closePage" />
</template>
