<script setup>
// Hangar Unit: an original giant machine standing in its dock at night. Its eyes run on your companion: they
// pulse on standby while it rests and light up when a session wakes. The cards are cockpit screens in
// armour frames. The stage does the rest (picture, rest, folding chat, card fit).
import photo from '../wallpaper.jpg'
import mask from './hero-mask.png'
import { IMG, UNIT, fragment } from './effects.js'
import { act, frame, step } from './layout.js'
import Stage from '../../stage/Stage.vue'
import Meters from './Meters.vue'
defineProps({ theme: { type: Object, default: null }, visible: { type: Boolean, default: true }, enabled: { type: Boolean, default: false }, sound: { type: Boolean, default: false } })
const show = { id: 'hangar-unit', photo, mask, fragment, frame: (w, h, grid) => frame(w, h, grid, IMG, UNIT), act, step, levels: { eyes: 0, flare: 0, steam: 0, alert: 0, weld: 0 } }
</script>

<template><Stage :show="show" :visible="visible" :enabled="enabled"><Meters :visible="visible" /></Stage></template>

<style>
/* a cockpit screen in an armour frame: cut corners, two white plates with bolts, thin cyan edges */
.home[data-stage='hangar-unit'] .widget:not(.gauges), .home[data-stage='hangar-unit'] .terminal-panel {
  --cut: 16px; --glass: 0.42; border: 0; border-radius: 0;
  clip-path: polygon(var(--cut) 0, 100% 0, 100% calc(100% - var(--cut)), calc(100% - var(--cut)) 100%, 0 100%, 0 var(--cut));
  background: repeating-linear-gradient(0deg, rgba(120, 220, 255, 0.035) 0 1px, transparent 1px 4px), linear-gradient(160deg, rgba(90, 200, 255, 0.13), rgba(90, 200, 255, 0.02) 42%, transparent), rgba(5, 12, 20, var(--glass));
  -webkit-backdrop-filter: blur(2px); backdrop-filter: blur(2px); box-shadow: none; text-shadow: 0 1px 2px #000, 0 0 8px rgba(0, 8, 16, 0.9); transition: background-color 0.25s, opacity 0.9s;
}
/* the frame is one drawing stretched by its corners, so the cuts and plates stay sharp at every size */
.home[data-stage='hangar-unit'] .widget-slot:not([data-widget='gauges'])::after, .home[data-stage='hangar-unit'] .terminal-panel::after {
  content: ''; position: absolute; inset: 0; z-index: 2; pointer-events: none; border: 48px solid rgb(0 0 0 / 0.01); /* not transparent: WKWebView skips a layer whose border has no colour, picture and all */
  border-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='160' viewBox='0 0 160 160'%3E%3Cpath d='M16 .8H159.2V144L144 159.2H.8V16Z' fill='none' stroke='%2363d4f5' stroke-opacity='.55' stroke-width='1.4'/%3E%3Cpath d='M0 46V16L16 0H46L41 5H18L5 18V41Z' fill='%23e9e6de'/%3E%3Cpath d='M160 114V144L144 160H114L119 155H142L155 142V119Z' fill='%23e9e6de'/%3E%3Cpath d='M5 41V18L18 5H41' fill='none' stroke='%23101820' stroke-opacity='.55'/%3E%3Cpath d='M160 0V24L155 19V5H141L136 0Z' fill='%23f08a24'/%3E%3Cpath d='M0 160V136L5 141V155H19L24 160Z' fill='%232b4a86'/%3E%3C/svg%3E") 48 / 48px stretch;
}
.home[data-stage='hangar-unit'] .widget { position: relative; }
.home[data-stage='hangar-unit'] .widget-slot > .widget:not(.gauges) { padding-inline: 18px 13px; }
/* titles: a cut navy plate with an orange lead */
.home[data-stage='hangar-unit'] .widget h3 { border: 0; padding-bottom: 2px; color: #eef7fb; font-weight: 700; letter-spacing: 0.14em; background: linear-gradient(90deg, #f08a24 0 14px, transparent 14px) left bottom / 100% 2px no-repeat, linear-gradient(90deg, rgba(99, 212, 245, 0.5), rgba(99, 212, 245, 0.05)) left bottom / 100% 1px no-repeat; }
.home[data-stage='hangar-unit'] .widget .title { color: #eef7fb; font-weight: 700; letter-spacing: 0.14em; }
.home[data-stage='hangar-unit'] .widget h3 .icon { color: #f08a24; }
.home[data-stage='hangar-unit'] .widget.clock { text-align: center; }
.home[data-stage='hangar-unit'] .widget.clock .time { font-weight: 700; letter-spacing: 0.07em; font-variant-numeric: tabular-nums; color: #dff8ff; text-shadow: 0 0 16px rgba(70, 215, 255, 0.65), 0 2px 3px #000; }
/* at rest the clock floats without its screen */
.home[data-stage='hangar-unit'][data-rest] .widget.clock { background: none; -webkit-backdrop-filter: none; backdrop-filter: none; }
/* the rings */
.home[data-stage='hangar-unit'] .unit-ring svg { filter: drop-shadow(0 6px 14px rgba(0, 0, 0, 0.75)); overflow: visible; }
.unit-ring .glass { fill: rgba(4, 11, 18, 0.74); }
.unit-ring .rim { fill: none; stroke: #e9e6de; stroke-width: 3.5; }
.unit-ring .inner { fill: none; stroke: rgba(99, 212, 245, 0.4); stroke-width: 1.2; }
.unit-ring polygon { fill: rgba(120, 190, 220, 0.16); transition: fill 0.5s; }
.unit-ring polygon.high { fill: rgba(240, 138, 36, 0.24); }
.unit-ring polygon.lit { fill: #4fdcff; }
.unit-ring polygon.lit.high, .unit-ring.hot polygon.lit { fill: #ff9a34; }
.unit-ring text { text-anchor: middle; font-family: inherit; fill: #eafaff; }
.unit-ring .num { font-size: 47px; font-weight: 700; letter-spacing: -0.01em; }
.unit-ring .unit { font-size: 15px; fill: #9fd2e4; }
.unit-ring .tag { fill: #e9e6de; }
.unit-ring .name { font-size: 20px; font-weight: 800; letter-spacing: 0.12em; fill: #14223c; }
.home[data-stage='hangar-unit'] .stage-dials { --d: min(33cqw, 100cqh - 4px); align-items: flex-end; }
/* buttons: armour switches; the main one is the orange one */
.home[data-stage='hangar-unit'] .widget button:not(.widget-close, .gear, .tick, .undo, .link, .x, [role='switch']), .home[data-stage='hangar-unit'] .manage-widgets { border: 0; border-radius: 0; clip-path: polygon(8px 0, 100% 0, 100% calc(100% - 8px), calc(100% - 8px) 100%, 0 100%, 0 8px); background: linear-gradient(180deg, #f3f0e9, #cfccc3); color: #14223c; font-weight: 700; text-shadow: none; box-shadow: none; }
.home[data-stage='hangar-unit'] .widget button:not(.widget-close, .gear, .tick, .undo, .link, .x, [role='switch']):hover, .home[data-stage='hangar-unit'] .manage-widgets:hover { background: linear-gradient(180deg, #ffffff, #bfeefb); }
.home[data-stage='hangar-unit'] .widget button.primary, .home[data-stage='hangar-unit'] .widget .go, .home[data-stage='hangar-unit'] .terminal-panel button.primary { border: 0; border-radius: 0; clip-path: polygon(8px 0, 100% 0, 100% calc(100% - 8px), calc(100% - 8px) 100%, 0 100%, 0 8px); background: linear-gradient(180deg, #ffb04d, #e87a12); color: #1b1206; font-weight: 700; text-shadow: none; box-shadow: none; }
.home[data-stage='hangar-unit'] button:focus-visible { outline: 2px solid #ffffff; outline-offset: -3px; }
</style>
