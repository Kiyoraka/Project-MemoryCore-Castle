// Settings > Keys > Voice: what the dropdown lists. Pure, so the page only draws it.

export const DEFAULT_VOICE = { value: '', label: 'Default voice' }

// ElevenLabs names can be a whole sentence; the list stays inside the window
const LABEL_MAX = 34
const short = (words) => ([...words].length > LABEL_MAX ? `${[...words].slice(0, LABEL_MAX - 1).join('').trimEnd()}…` : words)

/** The dropdown's options: the default first, then the account's voices by name. The chosen voice is
 * always among them, by its ID when the list does not have it (not read yet, or taken off the account). */
export function voiceOptions(voices, chosen) {
  const list = (voices ?? []).map((v) => ({ value: v.id, label: short(v.about ? `${v.name} (${v.about})` : v.name) }))
  if (chosen && !list.some((o) => o.value === chosen)) list.unshift({ value: chosen, label: chosen })
  return [DEFAULT_VOICE, ...list]
}

/** Whether the chosen voice has a ready-made sample to play. */
export const hasSample = (voices, chosen) => !!chosen && !!(voices ?? []).find((v) => v.id === chosen)?.sample

/** Whether a written ID can be one (letters and digits, as the core keeps it); empty is the default voice. */
export const isVoiceId = (words) => /^[A-Za-z0-9]{0,64}$/.test(String(words ?? '').trim())
