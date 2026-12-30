// The top bar's tabs in the member's own order (Settings `tabOrder`, a list of tab ids).

// The tabs in the saved order. A tab the order does not name (a room added in a later release)
// arrives right after the tab before it in Castle's own order, so a new room lands where Castle
// puts it even in a member's own order; an id that is no tab any more is passed over.
export function orderTabs(tabs, order = []) {
  const rank = new Map((order ?? []).map((id, i) => [id, i]))
  const out = tabs.filter((t) => rank.has(t.id)).sort((a, b) => rank.get(a.id) - rank.get(b.id))
  tabs.forEach((tab, i) => {
    if (rank.has(tab.id)) return
    const before = i > 0 ? out.findIndex((t) => t.id === tabs[i - 1].id) : -1
    out.splice(before + 1, 0, tab)
  })
  return out
}

// The ids with `from` moved onto `to`: before it when moving left, after it when moving right -
// the place the dragged tab was dropped on. The same list back when nothing moves.
export function moveTab(ids, from, to) {
  const i = ids.indexOf(from)
  const j = ids.indexOf(to)
  if (from === to || i < 0 || j < 0) return ids
  const next = ids.filter((id) => id !== from)
  const k = next.indexOf(to)
  next.splice(i < j ? k + 1 : k, 0, from)
  return next
}

// The visible neighbour a tab trades places with on Alt+Left / Alt+Right (null at either end).
export function neighbourOf(visibleIds, id, step) {
  const i = visibleIds.indexOf(id)
  if (i < 0) return null
  return visibleIds[i + step] ?? null
}

// How far a mouse wheel over the tabs moves them sideways. 0 leaves the wheel alone: every tab
// already fits, the wheel or trackpad goes sideways by itself, or Ctrl is held (zoom).
export function wheelShift({ deltaX, deltaY, ctrlKey }, { scrollWidth, clientWidth }) {
  if (scrollWidth <= clientWidth || ctrlKey || Math.abs(deltaX) >= Math.abs(deltaY)) return 0
  return deltaY
}
