// BRAIN's page side, pure: a brain's lines as Chat's own entries, its card's words, its day as one timeline.

/** A brain's talk as the entries Chat's bubbles take: the member's lines read, the brain's with its name; a voice
 *  and a picture follow the line they belong to. */
export function entriesOf(talk, label) {
  return (talk ?? []).flatMap((l) => {
    const base = { id: `brain-${l.who}-${l.atMs}`, at: l.at }
    if (l.who === 'member') return [{ ...base, role: 'member', text: l.text, state: 'read' }]
    if (l.who !== 'companion') return []
    const out = [{ ...base, role: 'companion', text: l.text, by: label, atMs: l.atMs }]
    if (l.voice) out.push({ ...base, id: `${base.id}-voice`, role: 'voice', text: l.text, path: l.voice })
    if (l.picture) out.push({ ...base, id: `${base.id}-picture`, role: 'picture', text: fileOf(l.picture), path: l.picture })
    return out
  })
}
const fileOf = (path) => String(path).split(/[\\/]/).pop()

/** The last lines of HOME's chat as a brain may be given them: words only, whose they are, the newest twelve. */
export function recentLines(history) {
  return (history ?? [])
    .filter((e) => (e.role === 'member' || e.role === 'companion') && e.text?.trim())
    .slice(-12)
    .map((e) => ({ member: e.role === 'member', text: e.text }))
}

/** The time for the member now, as their newest line carries it. */
export function localTime(now = new Date()) {
  return now.toLocaleString('en-GB', { weekday: 'long', day: 'numeric', month: 'long', hour: 'numeric', minute: '2-digit', hour12: true })
}

/** How full a brain's window is: { percent } when it says its window, else { tokens }, else null. */
export function meterOf(talk) {
  const l = (talk ?? []).findLast((x) => x.who === 'companion')
  if (!l) return null
  const used = (l.tokensIn ?? 0) + (l.tokensOut ?? 0)
  if (l.ctx) return { percent: Math.min(100, Math.round((used * 100) / l.ctx)), tokens: used }
  return used ? { tokens: used } : null
}

const LOG_WORDS = {
  came: (d) => (d ? `answers from now on, on ${d}` : 'answers from now on'),
  left: (d) => `rests; ${d} answers`,
  turn: (d) => `answered in ${d}`,
  diary: (d) => `wrote its dream diary of ${d}`,
  'diary failed': (d) => `could not write its diary: ${d}`,
  clear: () => 'began a fresh talk',
  compact: () => 'folded the talk into notes',
  voice: () => 'spoke a reply',
  picture: () => 'drew a picture',
  error: (d) => d,
  work: (d) => d,
  story: (d) => d,
}
/** One row of a brain's day in plain words. */
export function logWords(row) {
  return (LOG_WORDS[row.kind] ?? ((d) => `${row.kind} ${d}`.trim()))(row.detail ?? '')
}
export const isTrouble = (row) => row.kind === 'error' || row.kind === 'diary failed'

/** Every house's day as one timeline, newest first. */
export function recently(houses, most = 40) {
  return (houses ?? [])
    .flatMap((h) => (h.log ?? []).map((row, i) => ({ ...row, key: `${h.brain.id}-${row.atMs}-${i}`, label: h.brain.label })))
    .sort((a, b) => b.atMs - a.atMs)
    .slice(0, most)
}

/** The parts of the memory a brain may be told, for the ticks. */
export const TOLD = [
  { id: 'companion', label: 'Who your companion is', hint: 'its room card and traits' },
  { id: 'look', label: 'Its look and mood today', hint: '' },
  { id: 'now', label: 'What is going on now', hint: 'the session memory' },
  { id: 'projects', label: 'Your projects', hint: 'their names and status' },
  { id: 'diary', label: 'The recent diary', hint: 'private' },
  { id: 'profile', label: 'What it knows of you', hint: 'MY PROFILE, private' },
  { id: 'recent', label: "HOME's last lines", hint: 'the last 12, private' },
]

/** The names of the services a member may start from; anything else is typed. */
export const PROVIDER_STARTS = [
  { label: 'DeepSeek', base: 'https://api.deepseek.com' },
  { label: 'LM Studio', base: 'http://127.0.0.1:1234/v1' },
  { label: 'llama.cpp', base: 'http://127.0.0.1:8080/v1' },
]

/** Keep the key (empty forgets it) for the typed address, then save the choice as typed: reading the saved one
 *  back would put it over what was typed. */
export async function keepKey(choice, key, providerKey, set) {
  await providerKey(choice.provider.base, key)
  return set(choice)
}

/** One line saying where a brain's words go. */
export function roadWords(card) {
  if (!card.leaves) return 'Stays on your own computers.'
  return { codex: 'On your ChatGPT plan. What it is told goes to OpenAI.', claude: 'On your Claude plan. What it is told goes to Anthropic.' }[card.kind] ?? 'Online. What it is told goes to this service.'
}

const GB = 1024 ** 3
/** The window slider's stops up to the model's own limit: { size, label, fits, gb }. */
export function windowStops(info) {
  if (!info) return []
  const sizes = info.stops.filter((s) => s <= info.trained)
  if (info.trained && !sizes.includes(info.trained) && info.trained < info.stops.at(-1)) sizes.push(info.trained)
  return sizes.map((size) => ({ size, label: windowLabel(size), fits: size <= info.reachable, gb: Math.round(((size * info.perToken) / GB) * 10) / 10 }))
}
/** 16384 -> "16k", 1048576 -> "1M". */
export function windowLabel(size) {
  return size >= 1_000_000 ? `${Math.round((size / 1_048_576) * 10) / 10}M` : `${Math.round(size / 1024)}k`
}
/** Reply lengths in words; 0 is the model's own choice. */
export const WORD_STOPS = [0, 40, 80, 150, 250, 400]

/** Whether the main companion's newest line is its plan's own word that a limit is reached: short, and never a line
 *  that only talks about limits. */
export function saysLimit(text) {
  const t = String(text ?? '').trim()
  return t.length < 300 && /^(you['’]ve hit your\b.*\blimit\b|claude (ai )?usage limit reached|.*\bhit your usage limit\b)/i.test(t)
}
