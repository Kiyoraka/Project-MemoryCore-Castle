<script setup>
// Frontline Unit: an original giant machine in an air battle above the clouds, drawn as anime, with white armour cards.
// Its eyes and blade answer your companion: they idle low while it rests and surge when a session wakes.
// The stage does the rest (picture, rest, folding chat, card fit).
import sky from './sky.jpg'
import robot from './robot.png'
import flame from './flame.png'
import boom from './boom.png'
import foes from './foes.png'
import { IMG, UNIT, fragment } from './effects.js'
import { act, frame, step } from './layout.js'
import Stage from '../../stage/Stage.vue'
import Meters from './Meters.vue'
defineProps({ theme: { type: Object, default: null }, visible: { type: Boolean, default: true }, enabled: { type: Boolean, default: false }, sound: { type: Boolean, default: false } })
const show = { id: 'frontline-unit', layers: { sky, robot, flame, boom, foes }, tile: ['sky'], fragment, frame: (w, h, grid) => frame(w, h, grid, IMG, UNIT), act, step, levels: { eyes: 0, flare: 0, blade: 0, gleam: 0, shot: 0, hit: 0, burst: -1, foeA: 1, foeB: 1 } }
</script>

<template><Stage :show="show" :visible="visible" :enabled="enabled"><Meters :visible="visible" /></Stage></template>

<style>
/* white armour: a flat white plate with one hard cel shade, a dark ink outline and cut corners */
.home[data-stage='frontline-unit'] :is(.widget, .terminal-panel, .manage-widgets) {
  --ink: #131a2b; --text: #131a2b; --text-dim: #46526b; --stage-dim: #46526b; --stage-ok: #0b7a4b; --accent: #0a6fb5; --accent-2: #d2600a; --accent-3: #1f3f86; --line: rgba(19, 26, 43, 0.22); --hover: rgba(10, 111, 181, 0.12); --accent-text: #ffffff;
  --panel-background: rgba(255, 255, 255, 0.9); --widget-background: rgba(255, 255, 255, 0.9); color: var(--text); color-scheme: light;
}
.home[data-stage='frontline-unit'] .widget:not(.gauges), .home[data-stage='frontline-unit'] .terminal-panel {
  --cut: 16px; --glass: 0.7; border: 0; border-radius: 0; box-shadow: none; text-shadow: none;
  clip-path: polygon(var(--cut) 0, 100% 0, 100% calc(100% - var(--cut)), calc(100% - var(--cut)) 100%, 0 100%, 0 var(--cut));
  background: linear-gradient(118deg, transparent calc(100% - 92px), rgba(120, 134, 168, 0.20) calc(100% - 91px)), rgba(250, 250, 247, var(--glass)); -webkit-backdrop-filter: blur(3px) saturate(1.1); backdrop-filter: blur(3px) saturate(1.1); transition: background-color 0.25s, opacity 0.9s;
}
.home[data-stage='frontline-unit'] .widget-slot:is(:hover, :focus-within) > .widget:not(.gauges), .home[data-stage='frontline-unit'] .terminal-panel:is(:hover, :focus-within), .home[data-stage='frontline-unit'].arranging .widget:not(.gauges), .home[data-stage='frontline-unit'] .terminal-panel:not(:has(.asleep)) { --glass: 0.95; }
/* a resting chat is mostly window: the machine's arm shows through it */
.home[data-stage='frontline-unit'] .terminal-panel:has(.asleep):not(:hover, :focus-within, .wide) { --glass: 0.5; -webkit-backdrop-filter: none; backdrop-filter: none; }
.home[data-stage='frontline-unit'] .terminal-panel .asleep { text-shadow: 0 0 6px #fff, 0 0 14px #fff, 0 0 3px #fff; }
.home[data-stage='frontline-unit'] .automations-card .state:not(.ok), .home[data-stage='frontline-unit'] .widget :is(.error, .problem, .warn) { color: #b3261e; }
.home[data-stage='frontline-unit'] .sentinel.quiet .state { color: #0b7a4b; }
/* the frame is one drawing stretched by its corners: ink line, navy and orange corner blocks, bolts */
.home[data-stage='frontline-unit'] .widget-slot:not([data-widget='gauges'])::after, .home[data-stage='frontline-unit'] .terminal-panel::after {
  content: ''; position: absolute; inset: 0; z-index: 2; pointer-events: none; border: 48px solid rgb(0 0 0 / 0.01); /* not transparent: WKWebView skips a layer whose border has no colour, picture and all */
  border-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='160' viewBox='0 0 160 160'%3E%3Cpath d='M16.5 1.5H158.5V143.5L143.5 158.5H1.5V16.5Z' fill='none' stroke='%23131a2b' stroke-width='3'/%3E%3Cpath d='M1.5 40V16.5L16.5 1.5H40L34 8H19L8 19V34Z' fill='%23234a94' stroke='%23131a2b' stroke-width='1.6'/%3E%3Cpath d='M158.5 120V143.5L143.5 158.5H120L126 152H141L152 141V126Z' fill='%23f07c1c' stroke='%23131a2b' stroke-width='1.6'/%3E%3Ccircle cx='151' cy='9' r='2.1' fill='none' stroke='%23131a2b' stroke-width='1.3'/%3E%3Ccircle cx='9' cy='151' r='2.1' fill='none' stroke='%23131a2b' stroke-width='1.3'/%3E%3C/svg%3E") 48 / 48px stretch;
}
.home[data-stage='frontline-unit'] .widget { position: relative; }
.home[data-stage='frontline-unit'] .widget-slot > .widget:not(.gauges) { padding-inline: 18px 14px; }
.home[data-stage='frontline-unit'] .widget h3 { border: 0; padding-bottom: 3px; color: var(--ink); font-weight: 800; letter-spacing: 0.12em; background: linear-gradient(90deg, #f07c1c 0 18px, transparent 18px) left bottom / 100% 3px no-repeat, linear-gradient(90deg, #131a2b, rgba(19, 26, 43, 0.12)) left bottom / 100% 1.5px no-repeat; }
.home[data-stage='frontline-unit'] .widget .title { color: var(--ink); font-weight: 800; letter-spacing: 0.12em; }
.home[data-stage='frontline-unit'] .widget h3 .icon { color: #234a94; }
.home[data-stage='frontline-unit'] .widget.clock { text-align: center; }
.home[data-stage='frontline-unit'] .widget.clock .time { font-weight: 800; letter-spacing: 0.05em; font-variant-numeric: tabular-nums; color: var(--ink); text-shadow: none; }
/* at rest the clock floats without its plate: white letters with an ink outline, like a title card */
.home[data-stage='frontline-unit'][data-rest] .widget.clock { background: none; -webkit-backdrop-filter: none; backdrop-filter: none; }
.home[data-stage='frontline-unit'][data-rest] .widget.clock * { color: #fff; paint-order: stroke fill; -webkit-text-stroke: 5px #131a2b; }
/* the meters: three plates, side by side; stacked when the card is tall */
.home[data-stage='frontline-unit'] .stage-dials { gap: 12px; align-items: flex-end; justify-content: stretch; }
.unit-plate { --ink: #131a2b; flex: 1 1 0; min-width: 0; height: min(100%, 84px); box-sizing: border-box; display: grid; grid-template: 'name num' 1fr 'bar bar' auto / 1fr auto; gap: 5px 8px; align-items: center; padding: 9px 17px 12px 15px; color: var(--ink); background: linear-gradient(118deg, transparent calc(100% - 46px), #cfd5e2 calc(100% - 45px)), #fafaf7; clip-path: polygon(12px 0, 100% 0, 100% calc(100% - 12px), calc(100% - 12px) 100%, 0 100%, 0 12px); position: relative; }
.unit-plate::after { content: ''; position: absolute; inset: 0; pointer-events: none; border: 20px solid transparent; border-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='60' height='60' viewBox='0 0 60 60'%3E%3Cpath d='M12.6 1.5H58.5V47.4L47.4 58.5H1.5V12.6Z' fill='none' stroke='%23131a2b' stroke-width='3'/%3E%3C/svg%3E") 20 / 20px stretch; }
.unit-plate .name { grid-area: name; justify-self: start; padding: 2px 14px 2px 9px; font-size: 13px; font-weight: 800; letter-spacing: 0.12em; color: #fff; background: #234a94; clip-path: polygon(0 0, 100% 0, calc(100% - 8px) 100%, 0 100%); }
.unit-plate.cpu .name { background: #c4540a; }
.unit-plate .num { grid-area: num; font-size: 29px; line-height: 1; font-weight: 800; font-variant-numeric: tabular-nums; }
.unit-plate .num small { font-size: 14px; margin-left: 2px; }
.unit-plate .bar { grid-area: bar; display: flex; gap: 3px; height: 15px; }
.unit-plate .bar i { flex: 1; transform: skewX(-24deg); background: #dfe3ea; box-shadow: inset 0 0 0 1.4px rgba(19, 26, 43, 0.6); transition: background-color 0.4s; }
.unit-plate .bar i.high { background: #f8dcc3; }
.unit-plate .bar i.lit { background: #18b9dd; }
.unit-plate .bar i.lit.high, .unit-plate.hot .bar i.lit { background: #f07c1c; }
@container (max-aspect-ratio: 1.6) { .home[data-stage='frontline-unit'] .stage-dials { flex-direction: column; align-items: stretch; justify-content: flex-end; gap: 8px; }
.unit-plate { flex: 0 1 84px; } }
@container (max-width: 440px) { .unit-plate { padding-inline: 11px 12px; }
.unit-plate .name { font-size: 11px; padding-right: 11px; letter-spacing: 0.06em; }
.unit-plate .num { font-size: 22px; }
.unit-plate .bar { gap: 2px; }
.unit-plate .bar i:nth-child(even) { display: none; } }
/* buttons: navy switches with an ink edge; the main one is orange */
.home[data-stage='frontline-unit'] .widget button:not(.widget-close, .gear, .tick, .undo, .link, .x, [role='switch']), .home[data-stage='frontline-unit'] .manage-widgets { border: 0; border-radius: 0; clip-path: polygon(8px 0, 100% 0, 100% calc(100% - 8px), calc(100% - 8px) 100%, 0 100%, 0 8px); background: linear-gradient(180deg, #2c58ab 0 50%, #234a94 50%); color: #fff; font-weight: 700; text-shadow: none; box-shadow: none; }
.home[data-stage='frontline-unit'] .widget button:not(.widget-close, .gear, .tick, .undo, .link, .x, [role='switch']):hover, .home[data-stage='frontline-unit'] .manage-widgets:hover { background: #17336b; }
.home[data-stage='frontline-unit'] .widget button.primary, .home[data-stage='frontline-unit'] .widget .go, .home[data-stage='frontline-unit'] .terminal-panel button.primary { border: 0; border-radius: 0; clip-path: polygon(8px 0, 100% 0, 100% calc(100% - 8px), calc(100% - 8px) 100%, 0 100%, 0 8px); background: linear-gradient(180deg, #ff9a3c 0 50%, #f58a26 50%); color: #131a2b; font-weight: 800; text-shadow: none; box-shadow: none; }
.home[data-stage='frontline-unit'] button:focus-visible { outline: 2.5px solid #131a2b; outline-offset: -3px; }
</style>
