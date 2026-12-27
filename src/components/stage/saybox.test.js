import { describe, expect, it, vi } from 'vitest'
import { createRenderer, ssrContextKey } from 'vue'
import SayBox from './SayBox.vue'
import { useStage } from './useStage.js'

// The component's own state with nothing drawn: there is no DOM library here.
const { createApp } = createRenderer({ createComment: () => ({}), insert() {}, parentNode: () => null, nextSibling: () => null })
const box = (say) => createApp({ ...SayBox, render: () => null }, { say }).provide(ssrContextKey, {}).mount({}).$.setupState

describe('the words written for the story', () => {
  it('leave the box when the story takes them', async () => {
    const say = vi.fn(async () => true)
    const b = box(say)
    b.text = '  I cross the bridge '
    await b.send()
    expect(say).toHaveBeenCalledWith('I cross the bridge')
    expect(b.text).toBe('')
  })

  it.each([['asleep', async () => false], ['failed', async () => Promise.reject(new Error('gone'))]])('come back when they did not reach it (%s)', async (_, say) => {
    const b = box(say)
    b.text = 'I cross the bridge'
    await b.send()
    expect(b.text).toBe('I cross the bridge')
  })

  it('never write over newer words', async () => {
    let answer
    const b = box(() => new Promise((r) => (answer = r)))
    b.text = 'first'
    const sent = b.send()
    b.text = 'second'
    answer(false)
    await sent
    expect(b.text).toBe('second')
  })
})
