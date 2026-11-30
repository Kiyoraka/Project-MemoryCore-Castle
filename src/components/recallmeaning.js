// Settings > Database > Recall by meaning: the pure parts (the choices and the progress words).

/** The two models, the small one first (his pick, Nov 16 2026: e5-small by default, bge-m3 the larger). */
export const MODEL_CHOICES = [
  {
    name: 'e5-small',
    label: 'Small model',
    line: 'About 130 MB. Quick to read your diary; good at most memories.',
    tip: 'multilingual-e5-small: many languages, English and Malay included. Reading a long diary takes minutes.',
  },
  {
    name: 'bge-m3',
    label: 'Large model',
    line: 'About 560 MB. Slower to read your diary; the best at finding.',
    tip: 'bge-m3: many languages, and the better finder of the two. Reading a long diary can take up to an hour.',
  },
]

/** "2.1 MB", "135 MB", "1.2 GB". */
export function sizeOf(bytes) {
  const mb = (bytes ?? 0) / 1024 / 1024
  if (mb >= 1024) return `${(mb / 1024).toFixed(1)} GB`
  return mb >= 10 ? `${Math.round(mb)} MB` : `${mb.toFixed(1)} MB`
}

/** "Downloading... 43%" then "Reading your diary... 412 of 2,180 pieces". */
export function progressLine(step, done, total) {
  if (step === 'download') return `Downloading… ${total ? Math.min(100, Math.floor((done / total) * 100)) : 0}%`
  return `Reading your diary… ${Number(done).toLocaleString('en-US')} of ${Number(total).toLocaleString('en-US')} pieces`
}
