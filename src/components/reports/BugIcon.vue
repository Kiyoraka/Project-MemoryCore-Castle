<script setup>
defineProps({ size: { type: Number, default: 17 } })
</script>

<template>
  <svg :width="size" :height="size" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M8.5 7.5a3.5 3.5 0 0 1 7 0M7 11a3 3 0 0 1 3-3h4a3 3 0 0 1 3 3v4a5 5 0 0 1-10 0zM12 12v8M7 13H3M21 13h-4M7.5 9.5 4.5 7M16.5 9.5l3-2.5M7.6 17l-3.1 2.5M16.4 17l3.1 2.5M9 4 8 2.5M15 4l1-1.5" />
  </svg>
</template>
