// castle-pack.js - the one way a MemoryCore Castle pack talks to Castle (open source, MIT).
//
// A pack runs in a sealed frame: no network, no Castle internals. It asks Castle for what its
// pack.json permissions name, and Castle answers only those (see src/packs/permissions.js):
//
//   import { ask, on } from './castle-pack.js'
//   const month = await ask('finance.month', { month: '2026-11' })
//   on('drop', ({ paths }) => ask('finance.drop', { paths }))
//
// An ask Castle refuses rejects with its reason in plain words.

const pending = new Map()
const listeners = new Map()
let next = 1

window.addEventListener('message', (e) => {
  if (e.source !== window.parent) return
  const m = e.data
  if (!m || m.castlePack !== 1) return
  if (m.event) {
    for (const fn of listeners.get(m.event) ?? []) fn(m.value)
    return
  }
  const waiting = pending.get(m.id)
  if (!waiting) return
  pending.delete(m.id)
  if (m.ok) waiting.resolve(m.value)
  else waiting.reject(new Error(String(m.value ?? 'Castle refused that ask.')))
})

/** Ask Castle for one operation; resolves with its answer, rejects with its reason. */
export function ask(op, args = {}) {
  const id = next++
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject })
    window.parent.postMessage({ castlePack: 1, id, op, args }, '*')
  })
}

/** Hear an event Castle sends the pack ('drop', 'drop.enter', 'drop.over', 'drop.leave'). */
export function on(event, fn) {
  if (!listeners.has(event)) listeners.set(event, new Set())
  listeners.get(event).add(fn)
  return () => listeners.get(event)?.delete(fn)
}
