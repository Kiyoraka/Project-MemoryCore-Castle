import './loader/loader.js'
import { createApp } from 'vue'
import App from './App.vue'
import { catchProblems } from './components/problems.js'
// a theme's widget skin (theme.json widgetSkin), on top of the glass base
import './themes/skins.css'
import { isMac } from './platform.js'
// every window quiets its own players on a Mac, where no engine does it (soundquiet.js)
import './components/sound.js'

// Browser keys that would reload, print or search the page. Keys the terminal uses
// are handled there first, so only keys nothing else wanted are stopped here.
// On a Mac the same browser keys use ⌘ (meta) instead of Ctrl; Ctrl there belongs to the terminal.
const BLOCKED = isMac
  ? new Set(['F5', 'meta+r', 'meta+shift+r', 'meta+p', 'meta+f', 'meta+g', 'meta+shift+g', 'meta+u', 'meta+alt+u', 'F3', 'F7'])
  : new Set(['F5', 'ctrl+r', 'ctrl+shift+r', 'ctrl+p', 'ctrl+f', 'ctrl+g', 'ctrl+u', 'F3', 'F7'])

window.addEventListener('keydown', (event) => {
  if (event.defaultPrevented) return
  const name = event.key.length === 1 ? event.key.toLowerCase() : event.key
  const combo = isMac
    ? [event.metaKey && 'meta', event.altKey && 'alt', event.shiftKey && 'shift', name].filter(Boolean).join('+')
    : [event.ctrlKey && 'ctrl', event.shiftKey && 'shift', name].filter(Boolean).join('+')
  if (BLOCKED.has(combo) || BLOCKED.has(event.key)) event.preventDefault()
})

// A window on another screen is told what it is before the page loads (world.rs, browser.rs,
// browser_out.rs): { view: 'world', screen, lead, music, volume, config }, { view: 'identify', number },
// { view: 'browser' }, a tab's own window { view: 'browser-out', window, ids } or the card a dragged
// tab shows { view: 'browser-ghost', title, site, count, private, from }. A room in a window of its own
// (room_window.rs) is { view: 'room', room }.
// Dev only: http://localhost:<port>/?world=3d/crystal-isle&camera=orbit draws one world in the
// browser, for tuning a world.json by eye (MAKE-IT-YOURS, "A world of your own").
const devWorld = import.meta.env.DEV ? new URLSearchParams(location.search).get('world') : null
const view = devWorld
  ? { view: 'world', screen: 0, lead: false, config: { world: devWorld, camera: new URLSearchParams(location.search).get('camera') || 'orbit', holdMin: 8, holdMax: 20, glide: 'mix', shots: ['follow', 'wide', 'close', 'orbit', 'crane'], seconds: 15, shuffle: true } }
  : window.__CASTLE_VIEW__
// Dev only: ?stage=classic|cinema|book|messenger|jrpg shows the STORY stage with a sample beat.
const devStage = import.meta.env.DEV ? new URLSearchParams(location.search).get('stage') : null
// Dev only: ?diary=all|letter|journal|notebook shows the DIARY room's reading pages with a sample entry.
const devDiary = import.meta.env.DEV ? new URLSearchParams(location.search).get('diary') : null
// Dev only: ?theme-room=1 shows the THEME room's showroom over the default theme (&theme=<id> for another).
const devThemeRoom = import.meta.env.DEV ? new URLSearchParams(location.search).get('theme-room') : null
if (devThemeRoom) {
  Promise.all([import('./views/ThemeView.vue'), import('./themes/loader.js')]).then(([{ default: ThemeView }, loader]) => {
    loader.applyTheme(loader.chooseTheme(loader.builtInThemes(), new URLSearchParams(location.search).get('theme') || loader.DEFAULT_THEME_ID).theme)
    Object.assign(document.body.style, { margin: '0', background: 'var(--wallpaper) var(--wallpaper-position) / cover no-repeat fixed, #040817', color: 'var(--text)', fontFamily: "-apple-system, 'Segoe UI', system-ui, sans-serif" })
    Object.assign(document.getElementById('app').style, { position: 'fixed', inset: '0' })
    const q = new URLSearchParams(location.search)
    createApp(ThemeView, { companion: 'lyra', devStory: q.get('story') ?? '', devDiary: q.get('look') ?? '' }).mount('#app')
  })
} else if (devDiary) {
  import('./components/DiaryDemo.vue').then(({ default: DiaryDemo }) =>
    createApp(DiaryDemo, { design: devDiary, theme: new URLSearchParams(location.search).get('theme') ?? '' }).mount('#app'),
  )
} else if (devStage) {
  import('./components/stage/StageDemo.vue').then(({ default: StageDemo }) =>
    createApp(StageDemo, { look: devStage, faces: new URLSearchParams(location.search).get('faces') ?? '' }).mount('#app'),
  )
} else if (view?.view === 'world') {
  Object.assign(document.documentElement.style, { height: '100%', overflow: 'hidden' })
  Object.assign(document.body.style, { margin: '0', height: '100%', overflow: 'hidden', background: '#040817' })
  import('./worlds/WorldWindow.vue').then(({ default: WorldWindow }) => createApp(WorldWindow, { initial: view }).mount('#app'))
} else if (view?.view === 'room') {
  // a room in a window of its own (room_window.rs): the room's own component, alone
  import('./rooms/RoomWindow.vue').then(({ default: RoomWindow }) => createApp(RoomWindow, { initial: view }).mount('#app'))
} else if (view?.view === 'browser') {
  // the BROWSER window's own toolbar page (browser.rs); the web pages are separate webviews
  Object.assign(document.documentElement.style, { height: '100%', overflow: 'hidden' })
  Object.assign(document.body.style, { margin: '0', height: '100%', overflow: 'hidden', background: '#050b1f' })
  import('./browser/BrowserWindow.vue').then(({ default: BrowserWindow }) => createApp(BrowserWindow).mount('#app'))
} else if (view?.view === 'browser-ghost') {
  // the card a dragged browser tab shows (browser_out.rs): see-through around the card
  Object.assign(document.documentElement.style, { height: '100%', overflow: 'hidden', background: 'transparent' })
  Object.assign(document.body.style, { margin: '0', height: '100%', overflow: 'hidden', background: 'transparent' })
  import('./browser/BrowserGhost.vue').then(({ default: BrowserGhost }) => createApp(BrowserGhost, { initial: view }).mount('#app'))
} else if (view?.view === 'browser-out') {
  // a browser tab's window of its own (browser_out.rs): { window, ids }; the pages are separate webviews
  Object.assign(document.documentElement.style, { height: '100%', overflow: 'hidden' })
  Object.assign(document.body.style, { margin: '0', height: '100%', overflow: 'hidden', background: 'var(--background, #050b1f)' })
  import('./browser/BrowserOut.vue').then(({ default: BrowserOut }) => createApp(BrowserOut, { initial: view }).mount('#app'))
} else if (view?.view === 'identify') {
  // see-through, so only the number and its frame show over whatever is on that screen
  Object.assign(document.documentElement.style, { height: '100%', overflow: 'hidden', background: 'transparent' })
  Object.assign(document.body.style, { margin: '0', height: '100%', overflow: 'hidden', background: 'transparent' })
  import('./worlds/IdentifyNumber.vue').then(({ default: IdentifyNumber }) => createApp(IdentifyNumber, { number: Number(view.number) || 1 }).mount('#app'))
} else if (view?.view === 'worldsmith-overlay') {
  // WORLDSMITH's Translate Lens: a see-through window laid exactly over the game, only the bubbles show
  Object.assign(document.documentElement.style, { height: '100%', overflow: 'hidden', background: 'transparent' })
  Object.assign(document.body.style, { margin: '0', height: '100%', overflow: 'hidden', background: 'transparent' })
  import('./views/worldsmith/WorldsmithOverlay.vue').then(({ default: WorldsmithOverlay }) => createApp(WorldsmithOverlay, { initial: view }).mount('#app'))
} else {
  // the main window: the problems it meets are kept, and a client edition sends them (problems.js)
  const app = createApp(App)
  catchProblems(app)
  app.mount('#app')
}
