// Wearing a Castle theme: its colours are CSS variables (--background, --text, --accent ...) and the page's
// own names are mapped onto them in app.css. The pure parts are here, tested under node.

/** [r, g, b] 0..255 from "#rgb", "#rrggbb", "rgb(...)" or "rgba(...)"; null for anything else. */
export function rgbOf(colour) {
  const text = String(colour ?? '').trim().toLowerCase();
  let m = /^#([0-9a-f]{3})$/.exec(text);
  if (m) return [...m[1]].map((c) => parseInt(c + c, 16));
  m = /^#([0-9a-f]{6})([0-9a-f]{2})?$/.exec(text);
  if (m) return [0, 2, 4].map((i) => parseInt(m[1].slice(i, i + 2), 16));
  m = /^rgba?\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})\s*(?:,[^)]*)?\)$/.exec(text);
  if (m) return m.slice(1, 4).map((n) => Math.min(255, Number(n)));
  return null;
}

/** WCAG relative luminance, 0 (black) to 1 (white). */
export function luminance(rgb) {
  const lin = (v) => { const s = v / 255; return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4; };
  return 0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2]);
}

/**
 * What the page sets to wear a theme: the theme's own variables, the ink that reads on its accent, and
 * whether it is a light theme. A theme without a background, text and accent colour is not worn (null).
 */
export function wearable(theme) {
  const colors = theme?.colors;
  if (!colors || typeof colors !== 'object') return null;
  const vars = {};
  for (const [name, value] of Object.entries(colors)) {
    if (/^--[a-z0-9-]+$/.test(name) && typeof value === 'string' && value.length <= 160 && !/url\(|[;{}<>"'\\]/i.test(value)) vars[name] = value;
  }
  const background = rgbOf(vars['--background']);
  const accent = rgbOf(vars['--accent']);
  if (!background || !accent || !vars['--text']) return null;
  vars['--accent-ink'] = luminance(accent) > 0.4 ? '#0b1020' : '#ffffff';
  return { vars, light: luminance(background) > 0.5 };
}
