<script setup>
// Apex Night: a black and chrome muscle car parked on a wet neon street, engine on. The picture is still; light,
// fog, rain and neon live on it (effects.js), and the stage does the rest.
import photo from './hero.jpg'
import mask from './hero-mask.png'
import { CAR, IMG, fragment } from './effects.js'
import { drive, frame } from './layout.js'
import Stage from '../../stage/Stage.vue'
import Dials from './Dials.vue'
defineProps({ theme: { type: Object, default: null }, visible: { type: Boolean, default: true }, enabled: { type: Boolean, default: false }, sound: { type: Boolean, default: false } })
const show = {
  id: 'apex-night', photo, mask, fragment, frame: (w, h, grid) => frame(w, h, grid, IMG, CAR), act: drive, levels: { beam: 0, hum: 0 },
  step(s, dt, act) { s.beam += ((act === 'high-beam' ? 1 : 0) - s.beam) * (1 - Math.exp(-dt * 2.4)); s.hum = act === 'flicker' ? 1 : 0 },
}
</script>

<template><Stage :show="show" :visible="visible" :enabled="enabled"><Dials :visible="visible" /></Stage></template>

<style>
/* cards and panel: carbon weave, a metal edge, a tail-light line along the top, a bolt in each corner */
.home[data-stage='apex-night'] .widget, .home[data-stage='apex-night'] .terminal-panel {
  --bolt: radial-gradient(circle, #0b0b0d 0 1px, #8f9298 1.4px 2.4px, #26272b 2.8px 3.4px, transparent 3.8px);
  border: 1px solid rgba(255, 255, 255, 0.15); border-radius: 5px 18px 5px 18px;
  background: var(--bolt) left 6px top 6px / 9px 9px no-repeat, var(--bolt) right 6px bottom 6px / 9px 9px no-repeat, linear-gradient(165deg, rgba(255, 255, 255, 0.10), rgba(255, 255, 255, 0.015) 34%, transparent 60%), rgba(8, 8, 12, var(--glass));
  --glass: 0.3; -webkit-backdrop-filter: blur(1.5px); backdrop-filter: blur(1.5px); text-shadow: 0 1px 2px #000, 0 0 9px rgba(0, 0, 0, 0.85);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.34), inset 0 -1px 0 rgba(255, 255, 255, 0.08), 0 8px 22px rgba(0, 0, 0, 0.35);
  transition: background-color 0.25s, opacity 0.9s;
}
.home[data-stage='apex-night'] .widget-slot:not([data-widget='gauges'])::after, .home[data-stage='apex-night'] .terminal-panel::after { content: ''; position: absolute; top: -1px; left: 16px; right: 26px; height: 2px; border-radius: 2px; background: linear-gradient(90deg, transparent, #ff2a1c 14%, #ffb3a4 50%, #ff2a1c 86%, transparent); box-shadow: 0 0 10px rgba(255, 50, 30, 0.75), 0 3px 16px rgba(255, 40, 24, 0.35); pointer-events: none; }
.home[data-stage='apex-night'] .widget h3, .home[data-stage='apex-night'] .widget .title, .home[data-stage='apex-night'] .big-dial .label { font-style: italic; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; }
.home[data-stage='apex-night'] .widget { position: relative; }
.home[data-stage='apex-night'] .widget.clock { text-align: center; }
.home[data-stage='apex-night'] .widget.clock .time { font-style: italic; font-weight: 800; letter-spacing: 0.02em; font-variant-numeric: tabular-nums; text-shadow: 0 0 18px rgba(255, 70, 44, 0.55); }
.home[data-stage='apex-night'] .big-dial svg { filter: drop-shadow(0 0 12px rgba(255, 50, 28, 0.4)) drop-shadow(0 8px 14px rgba(0, 0, 0, 0.7)); }
.home[data-stage='apex-night'] .big-dial .label { text-shadow: 0 1px 6px #000; }
/* buttons: brushed metal rim; the main one glows like a start button */
.home[data-stage='apex-night'] .widget button:not(.widget-close, .gear, .tick, .undo, .link, .x, [role='switch']), .home[data-stage='apex-night'] .manage-widgets { border-radius: 4px 11px 4px 11px; border: 1px solid rgba(255, 255, 255, 0.26); background: linear-gradient(180deg, #34343a, #17171a 55%, #222226); color: var(--text); box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.22), 0 2px 6px rgba(0, 0, 0, 0.5); }
.home[data-stage='apex-night'] .widget button:not(.widget-close, .gear, .tick, .undo, .link, .x, [role='switch']):hover, .home[data-stage='apex-night'] .manage-widgets:hover { border-color: #ff6a55; box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.22), 0 0 12px rgba(255, 60, 40, 0.5); }
.home[data-stage='apex-night'] .widget button.primary, .home[data-stage='apex-night'] .widget .go, .home[data-stage='apex-night'] .terminal-panel button.primary { color: #fff; border-color: #ff8a78; background: radial-gradient(120% 160% at 50% 0, #ff5a47, #b3160c 60%, #6e0b05); box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.4), 0 0 14px rgba(255, 50, 30, 0.55); }
.home[data-stage='apex-night'] button:focus-visible { outline: 2px solid #ffd0c6; outline-offset: 2px; }
</style>
