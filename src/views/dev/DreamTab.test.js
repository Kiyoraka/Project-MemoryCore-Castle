// Which words and buttons Reality's page offers for one piece of work: the real template, with its state given.
import { describe, expect, it, vi } from 'vitest'
import { createSSRApp, ref } from 'vue'
import { renderToString } from 'vue/server-renderer'

let given
vi.mock('./useReality.js', async (original) => ({ ...(await original()), useReality: () => given }))
vi.mock('../../api/castle.js', () => ({}))
const { default: DreamTab } = await import('./DreamTab.vue')

async function shown(work, over = {}) {
  const { STATE } = await import('./useReality.js')
  const state = { STATE, works: [work], branch: work.branch, changes: null, task: '', busy: '', problem: '', asking: false, diff: null, work, working: false, ...over }
  given = Object.fromEntries(Object.entries(state).map(([k, v]) => [k, ref(v)]))
  const html = await renderToString(createSSRApp(DreamTab, { folder: 'A' }))
  const buttons = [...html.matchAll(/<button([^>]*)>(.*?)<\/button>/gs)].map((m) => ({ words: m[2].replace(/<[^>]*>/g, '').trim(), off: /\sdisabled/.test(m[1]) }))
  return { html, buttons, words: buttons.map((b) => b.words) }
}
const work = { branch: 'dream/a', task: 'fix the cart', steps: [], state: 'unsaved', account: 'The disk is full.\nI fixed the cart.' }

describe('work that could not be saved, on the page', () => {
  it('says so with its reason, and offers Try again and Drop but no Merge', async () => {
    const page = await shown(work)
    expect(page.words).toEqual(['Try again', 'Drop', 'New task'])
    expect(page.html).toContain('Not saved')
    expect(page.html).toMatch(/class="problem"[^>]*>The disk is full\.</)
  })

  it('warns that dropping loses the work', async () => {
    const page = await shown(work, { asking: true })
    expect(page.words).toEqual(['Try again', 'Drop it', 'Keep', 'New task'])
    expect(page.html).toContain('the work in it is lost')
  })
})
