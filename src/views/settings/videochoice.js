// Settings > Keys > Video: what the dropdown lists. Pure, so the page only draws it.

export const DEFAULT_VIDEO = { value: '', label: "Castle's default (2.0)" }

/** A version's name from its id: "dreamina-seedance-2-6-flash-261215" is "Seedance 2.6 Flash". An id of
 * another shape is shown as it is. */
export function videoName(id) {
  const m = /^(?:dreamina-)?seedance-(\d+)-(\d+)((?:-[a-z]+)*)(?:-\d{6})?$/.exec(id ?? '')
  if (!m) return id ?? ''
  const kind = m[3].split('-').filter(Boolean).map((w) => ` ${w[0].toUpperCase()}${w.slice(1)}`).join('')
  return `Seedance ${m[1]}.${m[2]}${kind}`
}

/** The dropdown's options: the default first, then what the key can see. Two builds of one version carry
 * their date. The chosen one is always among them, also when the list does not have it. */
export function videoOptions(models, chosen) {
  const list = (models ?? []).map((m) => ({ ...m }))
  if (chosen && !list.some((m) => m.id === chosen)) list.unshift({ id: chosen, retiring: false })
  const names = list.map((m) => videoName(m.id))
  return [DEFAULT_VIDEO, ...list.map((m, i) => {
    const date = names.filter((n) => n === names[i]).length > 1 ? /-(\d{6})$/.exec(m.id)?.[1] : ''
    return { value: m.id, label: `${names[i]}${date ? ` (${date})` : ''}${m.retiring ? ', retiring' : ''}` }
  })]
}
