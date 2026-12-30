import { readFileSync, readdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'
import { buildIndex, searchSettings } from '../src/components/settings/settingsearch.js'

const src = fileURLToPath(new URL('../src/', import.meta.url))
const code = readdirSync(src, { recursive: true }).map(String).filter((f) => /\.(js|vue)$/.test(f) && !/\.test\.js$/.test(f))

describe("Settings' search", () => {
  it('finds a setting from the words picked out while building', async () => {
    const { default: tags } = await import('../src/views/settings/ChatPane.vue?settings-tags')
    expect(Array.isArray(tags) && tags.length > 5).toBe(true)
    const index = buildIndex({ './settings/ChatPane.vue': tags })
    expect(index).toEqual(buildIndex({ './settings/ChatPane.vue': readFileSync(`${src}views/settings/ChatPane.vue`, 'utf8') }))
    expect(searchSettings(index, tags.find((t) => t.kind === 'row' && t.text).text)[0].page).toBe('chat')
  })
  it('ships no page of source text', () => {
    const asks = code.filter((f) => {
      const text = readFileSync(`${src}${f}`, 'utf8')
      return /\.(vue|js)\?raw/.test(text) || [...text.matchAll(/import\.meta\.glob\(([^)]*)\)/g)].some((m) => /\?raw/.test(m[1]) && /\.(vue|js)['"]/.test(m[1]))
    })
    expect(asks).toEqual([])
  })
})
