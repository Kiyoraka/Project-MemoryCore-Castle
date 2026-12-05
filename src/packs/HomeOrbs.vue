<script setup>
// The orbs a pack sealed by Kiyo places along the bottom of HOME (homeorbs.js). A click opens that
// pack's room over HOME in the theme's glass; the room stays alive once opened, so a pack's work goes
// on while the sheet is closed, and the pack may set its orb's badge (permissions.js home.badge).
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import PackRoom from './PackRoom.vue'
import { badgeWords, keepBadges, keptBadges, orbPicture, orbStyle, orbsOf } from './homeorbs.js'

const props = defineProps({
  packs: { type: Array, default: () => [] }, // packsList()
  theme: { type: Object, default: null },
  visible: { type: Boolean, default: true },
})

const orbs = computed(() => orbsOf(props.packs))
const badges = ref(keptBadges())
// every orb pack's room is started hidden as HOME starts and kept alive (his word, Dec 5 2026: Search runs
// on its own schedule, so it must be awake while Castle is open); the orb whose sheet is open now
const opened = ref([])
watch(orbs, (list) => {
  const packs = [...new Set(list.map((o) => o.pack))]
  if (packs.some((p) => !opened.value.includes(p))) opened.value = [...new Set([...opened.value, ...packs])]
}, { immediate: true })
const open = ref(null)

function press(orb) {
  if (!opened.value.includes(orb.pack)) opened.value = [...opened.value, orb.pack]
  open.value = orb
}
function close() {
  open.value = null
}
function onBadge(pack, { orb, count }) {
  badges.value = { ...badges.value, [`${pack}.${orb}`]: count }
  keepBadges(badges.value)
}
function onKey(event) {
  if (event.key === 'Escape' && open.value) close()
}
onMounted(() => window.addEventListener('keydown', onKey))
onBeforeUnmount(() => window.removeEventListener('keydown', onKey))
</script>

<template>
  <div v-if="orbs.length" class="home-orbs" :style="orbStyle(theme)">
    <div v-show="visible" class="row" role="toolbar" aria-label="Pack orbs">
      <button v-for="orb in orbs" :key="orb.key" class="orb" :class="{ on: open?.key === orb.key }" type="button" :aria-label="orb.label" @click="press(orb)">
        <span class="face">
          <img v-if="orbPicture(theme, orb.key)" :src="orbPicture(theme, orb.key)" alt="" />
          <span v-else class="initial">{{ orb.label.charAt(0) }}</span>
        </span>
        <span v-if="badgeWords(badges[orb.key])" class="badge">{{ badgeWords(badges[orb.key]) }}</span>
        <span class="label">{{ orb.label }}</span>
      </button>
    </div>
    <div v-show="open" class="veil" @click.self="close">
      <section class="sheet" role="dialog" :aria-label="open?.label ?? 'Pack'">
        <header>
          <span class="title">
            <img v-if="open && orbPicture(theme, open.key)" :src="orbPicture(theme, open.key)" alt="" class="title-icon" />
            <strong>{{ open?.label }}</strong>
          </span>
          <button class="close" type="button" aria-label="Close" @click="close">×</button>
        </header>
        <div class="body">
          <div v-for="pack in opened" v-show="open?.pack === pack" :key="pack" class="room">
            <PackRoom :id="pack" :active="open?.pack === pack" :orb="open?.pack === pack ? open.id : ''" :colours="theme?.orbs ?? null" @badge="onBadge(pack, $event)" />
          </div>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.row {
  position: absolute;
  left: 50%;
  bottom: 4%;
  transform: translateX(-50%);
  display: flex;
  gap: 34px;
  z-index: 6;
}
.orb {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 0;
  border: 0;
  background: none;
  color: var(--text);
  cursor: pointer;
}
.face {
  display: grid;
  place-items: center;
  width: var(--orb-size, 108px);
  height: var(--orb-size, 108px);
  overflow: hidden;
  border-radius: 50%;
  border: 2px solid var(--orb-ring, var(--accent));
  background: var(--widget-background, rgba(0, 0, 0, 0.4));
  box-shadow: 0 0 18px var(--orb-glow, var(--accent)), inset 0 0 14px rgba(0, 0, 0, 0.45);
  transition: transform 0.25s ease, box-shadow 0.25s ease;
}
.face img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.initial {
  font-size: calc(var(--orb-size, 108px) * 0.37);
  font-weight: 600;
  color: var(--orb-ring, var(--accent));
}
.orb:hover .face,
.orb.on .face,
.orb:focus-visible .face {
  transform: translateY(-4px) scale(1.04);
  box-shadow: 0 0 30px var(--orb-glow, var(--accent)), inset 0 0 14px rgba(0, 0, 0, 0.45);
}
.label {
  font-size: clamp(13px, calc(var(--orb-size, 108px) * 0.1), 18px);
  letter-spacing: 0.22em;
  text-shadow: 0 1px 6px rgba(0, 0, 0, 0.7);
}
.badge {
  position: absolute;
  top: 2px;
  right: 2px;
  min-width: calc(var(--orb-size, 108px) * 0.22);
  padding: 2px 7px;
  border-radius: 12px;
  font-size: clamp(12px, calc(var(--orb-size, 108px) * 0.1), 16px);
  background: var(--orb-ring, var(--accent));
  color: var(--background, #000);
  font-weight: 700;
}
.veil {
  position: fixed;
  inset: 0;
  z-index: 60;
  display: grid;
  place-items: center;
  background: rgba(0, 0, 0, 0.35);
  backdrop-filter: blur(4px);
}
.sheet {
  display: flex;
  flex-direction: column;
  /* one pop-up per orb (his pick, design search-analysis-popups-2): one panel wide */
  width: min(580px, 92vw);
  height: min(86vh, 900px);
  border: 1px solid var(--orb-ring, var(--line));
  box-shadow: 0 0 24px color-mix(in srgb, var(--orb-glow, var(--accent)) 40%, transparent);
  border-radius: 14px;
  background: var(--panel-background);
  backdrop-filter: blur(var(--glass-blur, 12px));
  overflow: hidden;
}
header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 16px;
  border-bottom: 1px solid var(--line);
  letter-spacing: 0.18em;
}
.title {
  display: inline-flex;
  align-items: center;
  gap: 10px;
}
.title-icon {
  width: 30px;
  height: 30px;
  border-radius: 50%;
  object-fit: cover;
}
.close {
  border: 0;
  background: none;
  color: var(--text);
  font-size: 22px;
  cursor: pointer;
}
.body {
  position: relative;
  flex: 1;
}
.room {
  position: absolute;
  inset: 0;
}
</style>
