import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { codexBoxHolds } from './codexbox.js'
import { readsCodexBox } from './providers.js'

// Codex 0.172.0's own screens, read from a 110 x 32 terminal (Windows, ConPTY), blank rows kept as
// TerminalPanel's screenLines gives them.
const FOOTER = '  GPT-5.6-Luna medium · D:\\work\\shop'
const screen = (...rows) => ['  >_ OpenAI Codex (v0.172.0)', '     D:\\work\\shop', '', '', ...rows, '', FOOTER, '']

describe('codexBoxHolds: the words still waiting in Codex\'s box', () => {
  const words = 'please look at the upload form and tell me why the button does not answer'

  it('holds when Enter was swallowed and the words sit in the box', () => {
    expect(codexBoxHolds(screen(`› ${words}`), words)).toBe(true)
  })

  it('does not hold once sent: the words move up as an echo and the box shows its placeholder', () => {
    const sent = screen('› reply with the single word ok', '• ok', '  Worked for 2s • 1:45 PM', '', '› Ask Codex to do anything')
    expect(codexBoxHolds(sent, 'reply with the single word ok')).toBe(false)
  })

  it('does not hold while Codex works on it: the box under the echo is empty', () => {
    const working = screen('› write a numbered list of twenty fruits', 'Working (0s • esc to interrupt)', '› Ask Codex to do anything')
    expect(codexBoxHolds(working, 'write a numbered list of twenty fruits')).toBe(false)
  })

  it('holds a pasted note of several lines, read from its first line', () => {
    const note = 'first line of a pasted note\nsecond line here\nthird line'
    expect(codexBoxHolds(screen('› first line of a pasted note', '  second line here', '  third line'), note)).toBe(true)
  })

  it('holds a long paste that Codex folds into a placeholder', () => {
    const big = Array.from({ length: 60 }, (_, i) => `line ${i} of a long note pasted into the box`).join('\n')
    expect(codexBoxHolds(screen('› [Pasted Content 2569 chars]'), big)).toBe(true)
    expect(codexBoxHolds(screen('› [Pasted Content 2569 chars]'), 'a short line'), 'a short line is never folded').toBe(false)
  })

  it('holds in a narrow window, where the box wraps before 40 characters', () => {
    expect(codexBoxHolds(screen('› please look at the upload', '  form and tell me why the', '  button does not answer'), words)).toBe(true)
  })

  it('never answers an approval: its options start with › too, and none holds the words', () => {
    const asking = screen(`› ${words}`, '', '  Allow command?', '› 1. Yes, proceed', '  2. No, and tell Codex what to do differently')
    expect(codexBoxHolds(asking, words)).toBe(false)
  })

  it('is false for other words, an empty box, an empty screen or empty words', () => {
    expect(codexBoxHolds(screen('› something else entirely'), words)).toBe(false)
    expect(codexBoxHolds(screen('›'), words)).toBe(false)
    expect(codexBoxHolds([], words)).toBe(false)
    expect(codexBoxHolds(screen(`› ${words}`), '   ')).toBe(false)
  })
})

describe('Chat checks Codex\'s box too', () => {
  it('reads the box for Codex only', () => {
    expect(readsCodexBox('codex')).toBe(true)
    for (const cli of ['claude', 'gemini', 'grok', undefined]) expect(readsCodexBox(cli)).toBe(false)
  })

  it('ChatView asks Codex\'s drawn screen before it gives up on a provider', () => {
    const source = readFileSync(new URL('./ChatView.vue', import.meta.url), 'utf8')
    const body = source.slice(source.indexOf('async function promptHolds'), source.indexOf('function watchLanding'))
    expect(body).toMatch(/readsCodexBox\(props\.cli\)\)\s*return codexBoxHolds\(props\.readScreen\(\d+\), text\)/)
    expect(body.indexOf('readsCodexBox')).toBeLessThan(body.indexOf('if (!isClaude.value) return false'))
  })
})
