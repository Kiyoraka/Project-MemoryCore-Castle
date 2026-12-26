import { isMac } from '../platform.js'

// The CLIs a companion can think with - the screens' side of Rust's `settings::Cli`.
// `offered`: shown as a choice in Settings and Setup. Grok is built but not
// offered until Chat can read its records (docs/provider-records.md: that needs one signed-in talk); a Castle
// whose settings already name it still shows it, so the choice never disappears from under the member.
// `measured`: the Usage card can read its limits.
// `windowsOnly`: proven on Windows alone, so a Mac does not offer it.
export const PROVIDERS = [
  { id: 'claude', label: 'Claude Code', offered: true, measured: true },
  { id: 'codex', label: 'Codex', offered: true, measured: true },
  { id: 'gemini', label: 'Gemini', offered: true, windowsOnly: true, measured: true },
  { id: 'grok', label: 'Grok', offered: false, measured: false },
]

// What each app's card says in Setup (its account, and how pictures are drawn).
const CARD_WORDS = {
  claude: 'Your Claude subscription. Pictures need a ChatGPT key.',
  codex: 'Your ChatGPT account. Draws pictures by itself.',
  gemini: 'Your Google account, its free plan too (Antigravity). Pictures need a ChatGPT key; the chat room and mail need Claude or Codex.',
  grok: 'Your xAI account. Pictures need a ChatGPT key.',
}

/** Whose account an app signs in with through Castle's own button; '' for one that signs in from its Log. */
export function signsInWith(cli) {
  return { gemini: 'Google', grok: 'xAI' }[cli] ?? ''
}

/** The words under an app's name on its Setup card. */
export function cardWords(cli) {
  return CARD_WORDS[cli] ?? ''
}

/** The name shown for a provider id; an unknown id is shown as it is. */
export function providerLabel(cli) {
  return PROVIDERS.find((p) => p.id === cli)?.label ?? String(cli ?? '')
}

/** The choices for "Thinks with": the offered providers, and the current one when it is not. */
export function offeredProviders(current, mac = isMac) {
  return PROVIDERS.filter((p) => (p.offered && !(mac && p.windowsOnly)) || p.id === current)
}

/** Chat reads Claude Code's own screen: its answer buttons, its mode pills, its send-now key. */
export function readsClaudeScreen(cli) {
  return cli === 'claude'
}

/** Chat reads Codex's input box on the Log screen, to see a message that did not leave it. */
export function readsCodexBox(cli) {
  return cli === 'codex'
}

/** The provider draws pictures by itself on its own plan, so no OpenAI key is asked for. */
export function drawsItself(cli) {
  return cli === 'codex'
}
