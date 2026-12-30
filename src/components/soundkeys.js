// The speaker's shortcut, while Castle is in front: Ctrl+Shift+K (⌘⇧K on a Mac). The mic
// has Ctrl+Shift+M, and PHOTO and SCRIPTORIUM answer most other letters, with or without Shift. Pure, tested.
export const SOUND_KEYS = 'Ctrl+Shift+K'

export function isSoundKey(event, mac) {
  // a room that took the keys first keeps them (the member may have chosen them for the mic)
  if (!event || event.defaultPrevented || event.repeat) return false
  if (event.target?.closest?.('[data-takes-keys]')) return false
  if (!event.shiftKey || event.altKey) return false
  if (mac ? !event.metaKey || event.ctrlKey : !event.ctrlKey || event.metaKey) return false
  // by the key's place, or by its letter on a layout that puts the letter elsewhere
  return event.code === 'KeyK' || String(event.key ?? '').toLowerCase() === 'k'
}
