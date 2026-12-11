// A room in a window of its own (room_window.rs): which rooms can move out, the list of rooms that
// are out after a move, and the words the top bar and the card left behind say.

/** The rooms that can live in a window of their own (the core's own list, in its order). WORLDSMITH,
 * SCRIPTORIUM and MUSIC end their session when taken down, and PHOTO and MUSIC keep an open picture or
 * song only in the page, so those stay in Castle until a move can carry them. */
export const ROOMS_OUT = ['chat', 'dev', 'story', 'studio']

export const canMoveOut = (room) => ROOMS_OUT.includes(room)

/** The rooms out after one `room-window` event ({ room, out }); anything else leaves the list as it is. */
export function outAfter(list, moved) {
  const now = (list ?? []).filter((room) => canMoveOut(room))
  if (!moved || !canMoveOut(moved.room)) return now
  const rest = now.filter((room) => room !== moved.room)
  return moved.out ? ROOMS_OUT.filter((room) => room === moved.room || rest.includes(room)) : rest
}

/** The top bar's button for the room on show: null when the room stays in Castle. */
export function moveButton(room, out, label = '') {
  if (!canMoveOut(room)) return null
  const name = label || room.toUpperCase()
  return (out ?? []).includes(room)
    ? { out: true, title: `Bring ${name} back into Castle` }
    : { out: false, title: `Open ${name} in a window of its own` }
}
