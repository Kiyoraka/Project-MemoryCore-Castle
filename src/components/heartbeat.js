// The page's heartbeat. Every two seconds the main page tells Castle it is alive and which tab is in front; ten
// seconds of silence while the window is shown is a freeze, and Castle keeps a CPU profile of it on this computer
// (src-tauri/src/page_watch.rs). A page busy past its timers cannot beat, and that silence is the signal. Each beat
// also carries a few cheap numbers about the page, so the line of a freeze says what filled it: script memory, the
// screen's elements, its pictures and how much of them is carried as data URLs.
import { invoke } from '@tauri-apps/api/core'

export const BEAT_MS = 2000
const MB = 1024 * 1024

/** The screen a picture belongs to: the element right under `main.screen` that holds it, by its first class. */
function ownerOf(img) {
  const top = img?.closest?.('main.screen > *')
  if (!top) return 'outside the screens'
  return top.classList?.[0] || String(top.tagName ?? '').toLowerCase() || 'a screen'
}

/** The page's numbers at this moment, from its document and performance. Pure for a given doc and perf. */
export function pageStats(doc = globalThis.document, perf = globalThis.performance) {
  const stats = {}
  const memory = perf?.memory
  if (memory) {
    stats.jsHeapMb = Math.round(memory.usedJSHeapSize / MB)
    stats.jsHeapLimitMb = Math.round(memory.jsHeapSizeLimit / MB)
  }
  if (doc) {
    stats.domNodes = doc.getElementsByTagName('*').length
    const images = doc.images ?? []
    stats.images = images.length
    let dataChars = 0
    const by = new Map()
    for (const img of images) {
      const src = img.currentSrc || img.src || ''
      if (!src.startsWith('data:')) continue
      dataChars += src.length
      const owner = ownerOf(img)
      by.set(owner, (by.get(owner) ?? 0) + src.length)
    }
    // a data URL's text, as the page holds it (two bytes a character)
    stats.dataUrlMb = Math.round((dataChars * 2) / MB)
    // which screens hold it, heaviest first
    if (by.size) {
      stats.dataUrlBy = [...by]
        .sort((a, b) => b[1] - a[1])
        .slice(0, 3)
        .map(([owner, chars]) => ({ by: owner, mb: Math.round(((chars * 2) / MB) * 10) / 10 }))
    }
  }
  return stats
}

/** Starts the beat; `tab()` names the tab in front. Returns the stop. */
export function startHeartbeat(
  tab,
  every = BEAT_MS,
  send = (t, stats) => invoke('page_beat', { tab: t, stats }),
  measure = pageStats,
) {
  const beat = () => {
    try {
      let stats = null
      try {
        stats = measure()
      } catch {
        // the numbers are a bonus; the beat itself always goes
      }
      Promise.resolve(send(String(tab() ?? ''), stats)).catch(() => {})
    } catch {
      // outside Castle (a test, a browser preview): nothing to tell
    }
  }
  beat()
  const id = setInterval(beat, every)
  return () => clearInterval(id)
}
