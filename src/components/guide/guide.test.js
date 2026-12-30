import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { CHAPTER_ICON, ROOM_PAGE, findPage, pagesOf, partsOf, readGuide, searchGuide, slugOf, unwrap } from './guide.js'

const root = new URL('../../../', import.meta.url)
const text = readFileSync(new URL('docs/user-guide.md', root), 'utf8')
const chapters = readGuide(text)
const app = readFileSync(new URL('src/App.vue', root), 'utf8')
const rooms = [...app.slice(app.indexOf('const allTabs = ['), app.indexOf('// dev only: ?tab=')).matchAll(/\{ id: '([a-z]+)', label:/g)].map((m) => m[1])

describe('reading the guide', () => {
  it('makes the anchors GitHub makes', () => {
    expect(slugOf('5. Backing up your memory')).toBe('5-backing-up-your-memory')
    expect(slugOf("Gemini as your companion's app (Windows)")).toBe('gemini-as-your-companions-app-windows')
  })

  it('reads steps with their three parts and picture, and leaves an ordinary list as words', () => {
    const [steps, words] = partsOf([
      '1. **Press Wake.**', '   - **What to press:** the button', '   - **What appears:** a green dot', '   - **If it does not:** wait', '', '   ![Wake](manual/a.webp)',
      '2. **Say hello.**', '   - **What appears:** an answer', '', 'Then:', '', '1. one', '2. two',
    ])
    expect(steps).toEqual({ kind: 'steps', steps: [
      { title: 'Press Wake', press: 'the button', appears: 'a green dot', otherwise: 'wait', picture: { alt: 'Wake', src: 'manual/a.webp' } },
      { title: 'Say hello', press: '', appears: 'an answer', otherwise: '', picture: null },
    ] })
    expect(words).toEqual({ kind: 'text', text: 'Then:\n\n1. one\n2. two' })
  })

  it('reads a table that starts with Nr as features, any other as words', () => {
    expect(partsOf(['| Nr | Name | What it does | How to |', '|---|---|---|---|', '| 1 | **Wake** | Starts | Step 1 |'])).toEqual([{ kind: 'features', rows: [{ nr: '1', name: '**Wake**', does: 'Starts', how: 'Step 1' }] }])
    expect(partsOf(['| Key | What |', '|---|---|', '| a | b |'])[0].kind).toBe('text')
  })

  it('joins words wrapped in the file, and leaves lists, tables, quotes and code as they are', () => {
    expect(unwrap('One line\nand its rest.\n\n- a row\n  goes on\n- another\n1. first\n   more\nend')).toBe('One line and its rest.\n\n- a row goes on\n- another\n1. first more end')
    const kept = '| a | b |\n|---|---|\n| 1 | 2 |\n\n> said\n\n```text\none\ntwo\n```\nafter'
    expect(unwrap(kept)).toBe(kept)
  })

  it('finds what is typed, a name before a mention', () => {
    expect(searchGuide(chapters, 'desktop')[0].section.title).toBe('DESKTOP')
    expect(searchGuide(chapters, 'waking companion')[0].section.title).toBe('Waking your companion')
    expect(searchGuide(chapters, 'zzqx')).toEqual([])
    expect(searchGuide(chapters, '  ')).toEqual([])
  })
})

describe('the guide as it stands', () => {
  it('loses no chapter', () => {
    expect(chapters.length).toBe([...text.matchAll(/^## /gm)].length - 1)
    expect(chapters.filter((c) => c.number).map((c) => c.number)).toEqual(chapters.filter((c) => c.number).map((_, i) => i + 1))
    for (const c of chapters) expect(c.number === null || CHAPTER_ICON[c.number], c.title).toBeTruthy()
  })

  it('has every link inside it land', () => {
    for (const [, anchor] of text.matchAll(/\]\((#[^)]+)\)/g)) if (anchor !== '#contents') expect(findPage(chapters, anchor), anchor).toBeTruthy()
  })

  it('opens on its own page for every room that has one', () => {
    for (const [room, anchor] of Object.entries(ROOM_PAGE)) expect(findPage(chapters, anchor), room).toBeTruthy()
    // every room has one (COMPANY is a special edition's own room, not the public Castle's)
    expect(rooms.filter((r) => r !== 'company' && !ROOM_PAGE[r])).toEqual([])
  })

  it('shows only WebP pictures that are there and not too heavy, and keeps none it does not show', () => {
    const named = [...text.matchAll(/!\[[^\]]*\]\(([^)\s]+)\)/g)].map((m) => m[1])
    for (const src of named) {
      expect(src, src).toMatch(/^(manual|screenshots)\/[a-z0-9-]+\.webp$/)
      const file = new URL(`docs/${src}`, root)
      expect(existsSync(file), src).toBe(true)
      expect(statSync(file).size, src).toBeLessThan(150 * 1024)
    }
    // (the camera's own lists stand beside them: shots.json, its lock and features.json)
    expect(readdirSync(new URL('docs/manual/', root)).filter((f) => !f.endsWith('.json') && !named.includes(`manual/${f}`))).toEqual([])
  })

  it('has a step for every "Step n" its tables point at', () => {
    for (const { section } of pagesOf(chapters)) {
      const steps = section.parts.find((p) => p.kind === 'steps')?.steps.length ?? 0
      for (const row of section.parts.filter((p) => p.kind === 'features').flatMap((p) => p.rows)) {
        const n = row.how.match(/^Step (\d+)$/)?.[1]
        if (n) expect(Number(n), `${section.title}: ${row.name}`).toBeLessThanOrEqual(steps)
      }
    }
  })
})
