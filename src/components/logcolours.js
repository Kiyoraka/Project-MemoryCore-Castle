// The Log's colours, from the text and accent colours of the panel it sits in. A theme may give its
// panels a light ground and dark words (Frontline Unit): there the terminal also darkens what the CLI
// prints too pale to read, which it writes for a dark ground.
const LIGHT_PANEL_CONTRAST = 4.5

/** How bright a colour is, 0 to 1; null for one written in a way this does not know. */
export function brightness(colour) {
  const text = String(colour ?? '').trim()
  const hex = /^#([0-9a-f]{3}|[0-9a-f]{6})(?:[0-9a-f]{2})?$/i.exec(text)
  const [r, g, b] = hex
    ? (hex[1].length === 3 ? [...hex[1]].map((d) => d + d) : hex[1].match(/../g)).map((d) => parseInt(d, 16))
    : (/^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)/i.exec(text)?.slice(1).map(Number) ?? [])
  return b === undefined ? null : (0.299 * r + 0.587 * g + 0.114 * b) / 255
}

/** xterm's options for a panel with these colours. The ground stays see-through either way. */
export function logColours({ text, accent }) {
  const bright = brightness(text)
  const light = bright !== null && bright < 0.4
  return {
    minimumContrastRatio: light ? LIGHT_PANEL_CONTRAST : 1,
    theme: {
      background: light ? 'rgba(255, 255, 255, 0)' : 'rgba(0, 0, 0, 0)',
      foreground: text,
      cursor: accent,
      selectionBackground: 'rgba(143, 184, 255, 0.35)',
    },
  }
}
