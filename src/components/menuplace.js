// Where a menu opened at the pointer goes: at the pointer, moved back in when it would leave the window.

const EDGE = 4

/** { x, y } for a menu of this drawn size, wholly inside the window (never past its left or top). Pure. */
export function insideWindow({ x, y }, menu, page = window) {
  const keep = (at, size, room) => Math.max(EDGE, Math.min(at, room - size - EDGE))
  return { x: keep(x, menu.offsetWidth, page.innerWidth), y: keep(y, menu.offsetHeight, page.innerHeight) }
}
