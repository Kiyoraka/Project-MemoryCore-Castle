import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'

// ChatView's script setup runs top to bottom: a watch whose getter runs at once (the DEV chips'
// badge) reads `items`, so everything `items` reads must be declared above it, or the chat throws
// "Cannot access ... before initialization" as it opens (found in the 0.10.0 release check).
describe('ChatView.vue', () => {
  const source = readFileSync(new URL('./ChatView.vue', import.meta.url), 'utf8')
  const at = (needle) => {
    const i = source.indexOf(needle)
    expect(i, needle).toBeGreaterThan(-1)
    return i
  }

  it('declares what items reads before items itself', () => {
    const items = at('const items = computed(')
    for (const name of ['waitingPlan', 'reactions', 'devTabs', 'entries']) {
      const declared = source.search(new RegExp(`const ${name} = `))
      expect(declared, `${name} is declared`).toBeGreaterThan(-1)
      expect(declared, `${name} comes before items`).toBeLessThan(items)
    }
  })

  it('reads items in an immediate getter only after items is declared', () => {
    expect(at('badgeChips(items.value')).toBeGreaterThan(at('const items = computed('))
  })

  // A DEV tab's history rewinds its record (a room moved into or out of a window of its own): the
  // first poll then brings the whole talk. A history answer that lands after that poll would empty
  // Chat again, so a poll asks the core only once the history has been read.
  it('polls only after the first history read has landed', () => {
    const poll = at('async function poll()')
    const waits = source.indexOf('await historyRead', poll)
    expect(waits, 'poll waits for the history').toBeGreaterThan(poll)
    expect(waits, 'before it asks the core').toBeLessThan(at('answer = await chatPoll('))
    const firstPoll = source.search(/onMounted\(\(\) => \{\r?\n\s*poll\(\)/)
    expect(firstPoll, 'the mount that polls').toBeGreaterThan(-1)
    expect(at('historyRead = chatHistory('), 'history is read first').toBeLessThan(firstPoll)
  })
})
