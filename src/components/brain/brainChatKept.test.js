import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'

// A brain's chat holds the unsent draft and the reply being written, so another tab hides it and never takes it down.
describe("a brain's chat under another tab", () => {
  const panel = readFileSync(new URL('../TerminalPanel.vue', import.meta.url), 'utf8')
  const chat = readFileSync(new URL('./BrainChat.vue', import.meta.url), 'utf8')
  const tag = panel.match(/<BrainChat [^>]*\/>/)?.[0] ?? ''
  const box = panel.match(/<div ([^\n]*)>\s*<BrainChat /)?.[1] ?? ''

  it('stays mounted while a brain answers and is only hidden', () => {
    expect(box).toContain('v-if="dreaming()"')
    expect(box).toContain('v-show="view === \'chat\'"')
  })

  it('counts as visible only while the chat is on show', () => {
    expect(tag).toContain(':visible="view === \'chat\' && shown"')
  })

  it("starts afresh for another house: a provider's is named by its label and model", () => {
    expect(tag).toContain(':key="dreaming().kind + dreaming().model + dreaming().label"')
  })

  it('plays nothing once it is taken down', () => {
    expect(chat).toMatch(/function play\(entry\) \{\s*if \(gone\) return/)
  })
})
