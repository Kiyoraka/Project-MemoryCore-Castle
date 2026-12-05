// The round buttons a pack sealed by Kiyo places along the bottom of HOME (his word, Dec 5 2026: "just
// like me button below bottom"). packs.rs sends a pack's orbs only when it starts and carries his
// seal; the theme gives them their look (loader.js orbsOf). Pure parts, tested.

const BADGES_KEY = 'castle.home.orbs.badges'

/** Every orb of the installed packs, in pack order: [{ key: '<pack>.<orb>', pack, id, label }]. */
export function orbsOf(packs = []) {
  const out = []
  for (const p of packs ?? []) {
    if (!p?.ok || !p.sealed || !Array.isArray(p.home?.orbs)) continue
    for (const o of p.home.orbs.slice(0, 4)) {
      if (typeof o?.id !== 'string' || !o.id || typeof o.label !== 'string' || !o.label.trim()) continue
      out.push({ key: `${p.id}.${o.id}`, pack: p.id, id: o.id, label: o.label.trim().slice(0, 16) })
    }
  }
  return out
}

/** The theme's picture for an orb, or null (the orb then shows its label's first letter). */
export function orbPicture(theme, key) {
  return theme?.orbs?.images?.[key] ?? null
}

/** The CSS values the theme gives the orbs' ring and glow. */
export function orbStyle(theme) {
  const style = {}
  if (theme?.orbs?.ring) style['--orb-ring'] = theme.orbs.ring
  if (theme?.orbs?.glow) style['--orb-glow'] = theme.orbs.glow
  if (theme?.orbs?.size) style['--orb-size'] = `${theme.orbs.size}px`
  return style
}

/** A badge's words: '' for none, the count up to 99, then 99+. */
export function badgeWords(count) {
  const n = Math.max(0, Math.round(Number(count) || 0))
  return n === 0 ? '' : n > 99 ? '99+' : String(n)
}

/** The badges kept from the last visit: { '<pack>.<orb>': count }. */
export function keptBadges(storage = globalThis.localStorage) {
  try {
    const v = JSON.parse(storage?.getItem(BADGES_KEY) ?? '{}')
    return v && typeof v === 'object' && !Array.isArray(v) ? v : {}
  } catch {
    return {}
  }
}

export function keepBadges(badges, storage = globalThis.localStorage) {
  try {
    storage?.setItem(BADGES_KEY, JSON.stringify(badges))
  } catch {
    // a full or missing store keeps nothing
  }
}
